# Relay.kt — notes (sidecar of Relay.md)

Depth material for the Octo relay cluster core. Read Relay.md first. Citations use `Relay.kt:N` for jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt.

## 1. Object graph and construction order

Constructor argument order: `id, conference, parentLogger, meshId, iceControlling, useUniquePort, clock` (Relay.kt:124-145). Construction side effects, in order:

1. Child logger with `relayId` context (Relay.kt:150).
2. Signaling caches: `payloadTypes`, `rtpExtensions`, `extmapAllowMixed` (Relay.kt:156-167).
3. SCTP handler + pipeline, only if `SctpConfig.enabled` (Relay.kt:174, 200-205).
4. WebSocket password (`generateColibriWebSocketPassword`, Relay.kt:212).
5. `IceTransport(unique port, advertisePrivateAddresses=true, iceControlling)` (Relay.kt:214-222) and `DtlsTransport` with `CryptexConfig.relay` (Relay.kt:224).
6. Endpoint maps: `relayedEndpoints` (id -> endpoint), `endpointsBySsrc` (ssrc -> endpoint), one shared `endpointsLock`; `senders` is a separate `ConcurrentHashMap` (Relay.kt:234-238).
7. `Statistics` (Relay.kt:240) and the RTT listener that fires once and self-removes (Relay.kt:246-254).
8. The transceiver (Relay.kt:258-291) — see below.
9. `RelayMessageTransport` (Relay.kt:303-307).
10. init: subscribe to `conference.encodingsManager`, wire ICE + DTLS handlers, `VideobridgeMetrics.totalRelays.inc()` (Relay.kt:309-315).

`Conference.createRelay` double-checks expiry and duplicate ids around the constructor call, and expires the fresh relay if the conference expired while it was being built (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:916-944). Port this race guard: relay construction is slow (ICE agent allocation) and must not hold the conference lock.

## 2. The three media planes

The relay runs three disjoint planes; confusing them is the top porting risk.

- **Relayed endpoint receive** (most media): ICE -> `handleMediaPacket` -> SSRC lookup -> `RelayedEndpoint.handleIncomingPacket` -> that endpoint's `RtpReceiverImpl` pipeline (Relay.kt:613-635; RelayedEndpoint.kt:198). The relay transceiver never sees these packets.
- **Relay transceiver** (leftovers): RTCP from non-endpoint senders (feedback sources) (Relay.kt:630-634), and locally generated RTCP from relayed-endpoint receivers forwarded into `relay.transceiver.sendPacket` (RelayedEndpoint.kt:101-103). The transceiver's outgoing packets go through `setOutgoingPacketHandler` into the SRTP queue (Relay.kt:411-416).
- **Per-endpoint send** (`RelayEndpointSender`, one per local endpoint that sends toward this relay): created on demand in `send` when `packetInfo.endpointId` is set (Relay.kt:993-999, 797-822). Its `RtpSenderImpl` output feeds the same shared SRTP queue via `relay.doSendSrtp` (RelayEndpointSender.kt:84-103).

Ownership invariant: one `SrtpTransformers` instance flows to the transceiver, every `RelayedEndpoint`, and every `RelayEndpointSender` after DTLS (Relay.kt:463-486). Late-created endpoints/senders get the stored instance immediately (Relay.kt:749, 811). So transformer distribution is a constructor-time and update-time concern, never a per-packet one.

## 3. RTCP fan-out algorithm (doRtcpCallbacks)

Input: an RTCP packet and the `endpointId` of the notifier that produced it (null for packets the relay generated itself).

1. Collect all SSRCs: sender SSRC plus, per compound sub-packet, FIR media sender SSRC, SR/RR report-block SSRCs, SDES chunk SSRCs, BYE SSRCs (Relay.kt:907-927).
2. Map each SSRC through `conference.getEndpointBySsrc` into a set of endpoint ids; remove the origin `endpointId` (Relay.kt:937-939).
3. For each id, call the callback on the `RelayedEndpoint`'s notifier and on the `RelayEndpointSender`'s notifier — the comment notes an id lives in only one of the two (Relay.kt:941-945).
4. If the origin `endpointId` was non-null, also call the relay transceiver's notifier (Relay.kt:947-949).

Both `rtcpPacketReceived` and `rtcpPacketSent` notify with `external = true` (Relay.kt:952-958). Combined with external listener registration (Relay.kt:278-288, 287), the `RtcpEventNotifier` external rule turns this into: a relay never receives its own relayed RTCP back. This is the cascade echo guard. The Rust port must keep the `(packet, originId)` signature and the origin exclusion; dropping the parameter double-delivers PLIs in multi-bridge meshes.

## 4. WebSocket vs SCTP role selection

Which side is the WebSocket client is a colibri2 negotiation outcome: the focus rewrites the transport of exactly one side to carry the WebSocket URL (jicofo Colibri2Session facts 12-14). Bridge side:

- The URL-bearing side dials: `setTransportInfo` sees a `WebSocketPacketExtension` and calls `messageTransport.connectToWebsocket(url)` (Relay.kt:542-543).
- The advertising side: `describeTransport` appends relay URLs only when `sctpTransport == null` and `messageTransport.isActive` is false (Relay.kt:551-578). `isActive` means "a URL was signaled to us" (RelayMessageTransport.kt:298-299), so the client side never advertises.
- SCTP replaces this entirely when a `<sctp>` element arrives: then `describeTransport` emits no WebSocket advertisement (Relay.kt:551) and datachannel messages take the `incomingDataChannelMessagesQueue` path (Relay.kt:339-354).

Port both paths; the choice is remote-signaled, not config-driven.

## 5. Mesh semantics

`meshId` tags the relay link (Relay.kt:138). Two loop-prevention rules use it: `wants` rejects inbound packets whose `RelayedPacketInfo.meshId` equals this relay's mesh (Relay.kt:972-974), and message routing (`sendMessageFromRelay`, Conference.java:514-531) forwards to relays of other meshes only. So one bridge can sit in several meshes without ping-ponging traffic inside one mesh.

## 6. Expiry ordering

`expire()` (Relay.kt:1080-1112): set expired -> expire endpoints and senders -> `conference.relayExpired(this)` -> aggregate stats -> stop transceiver/SRTP -> teardown -> close message transport -> stop SCTP -> unsubscribe encodings manager -> stop DTLS then ICE -> close send queue. All inside try/catch with error logging. The Rust port should keep stats aggregation before transport teardown (the counters read transceiver stats, Relay.kt:1032-1041) and keep the idempotence via the `expired` flag (checked by the 30 s transport timeout, Relay.kt:878-883).

## 7. Metrics emitted

`totalRelays` (inc on create, Relay.kt:314), `relaysIceFailed` (Relay.kt:423), `numRelaysNoMessageTransportAfterDelay` (Relay.kt:881), `relaysDtlsFailed` (Relay.kt:1076), plus the four `updateStatsOnExpire` adds (Relay.kt:1043-1077) and the two queue counters (Relay.kt:1115-1137). Keep metric names identical; the stats shim exports several of them verbatim (VideobridgeStatisticsShim.kt:176-206).
