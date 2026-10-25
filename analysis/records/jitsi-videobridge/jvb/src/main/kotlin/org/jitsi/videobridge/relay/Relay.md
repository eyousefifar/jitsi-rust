---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt
lang: kt
loc: 1256
kind: source
priority: 1
target: bridge
subsystem: control.relay
status: done
decision: port
risk: high
requirements: [R-mx-005, R-mx-006, R-mx-008, R-tp-001]
touchpoints: [colibri-relay-ws, "conference-modify@jitsi:colibri2", RTCP, SRTP, SCTP datachannel]
rust_crates: [tokio, bytes, tracing]
perf_items: 3
tests_to_port: []
fixtures_needed: ["relay/", "rtcp/", "colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/TransportConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/relay/RelayedPacketInfo.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelPacket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelProtocolConstants.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSdesPacket.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
---
## Purpose

`Relay` models one remote videobridge in a Colibri2 conference (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:120-124). It is the bridge half of a bridge-to-bridge link: it owns the ICE/DTLS/SRTP transport to the peer bridge, the `colibri-relay-ws` control channel, and the fan-out of media between the peer's relayed endpoints and the local conference. Deep facts live in [Relay-notes.md](Relay-notes.md).

## In the system

`Conference.createRelay` is the only constructor. It rejects duplicates, builds the Relay outside the lock, and registers it under `relaysById` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:916-944). The Colibri2 handler drives it: `handleColibri2Relay` expires, creates, and updates relays from `<relay>` elements (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:402-423). The focus-side counterpart is `Colibri2Session` with its inner `Relay` (`CascadeLink`), and the topology math is `Cascade` ([[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]], [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]; docs/06-topology.md conformance row 20). `RelayedEndpoint` and `RelayEndpointSender` are the per-remote-endpoint receive and send halves; the relay's own `Transceiver` handles only packets nobody else claims (Relay.kt:256-258). docs/02-media-plane.md#6 item 3 names the one-transceiver-per-endpoint relay model.

## Behavior notes

1. Payload types, RTP extensions, and `extmap-allow-mixed` are signaled once per relay and re-applied to every existing and future relayed endpoint and sender (Relay.kt:152-167, 749-752, 824-856). `addRtpExtension` silently drops `transport-cc` and `abs-send-time`: "We don't want to do any BWE for relay-relay channels" (Relay.kt:833-839).
2. ICE runs in unique-port mode with private addresses advertised (Relay.kt:214-222). Inbound datagrams demux on `looksLikeDtls`; DTLS goes to `DtlsTransport.enqueueBuffer`, everything else becomes a `RelayedPacketInfo` carrying the mesh id and enters `handleMediaPacket` (Relay.kt:387-406).
3. `handleMediaPacket` routes RTP by header SSRC and RTCP by sender SSRC to the `RelayedEndpoint` that owns the SSRC (Relay.kt:613-635). RTP for an unknown SSRC is dropped and its buffer returned (Relay.kt:620-621); RTCP from a non-endpoint sender goes to the relay transceiver, because it is "probably from a feedback source" (Relay.kt:630-634).
4. The relay transceiver keeps the conference local audio/video SSRCs, retains only the VLA extension, and swaps the keyframe cost supplier to `getKeyframeCost`, which resolves costs from the relayed endpoint that owns the SSRC (Relay.kt:268-291, 293-298). See [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]] (cost supplier replaced at Relay.kt:290, 816).
5. Outbound media: `wants` accepts video, audio, SR, PLI, and FIR only while ICE and DTLS are connected, and rejects packets from the same mesh (`packet.meshId == meshId`) to break relay loops (Relay.kt:965-991). `send` routes packets with an `endpointId` to a lazily created `RelayEndpointSender`, everything else to the transceiver (Relay.kt:993-999, 797-822).
6. The final send hop is one `PacketInfoQueue` per relay on the IO pool, sized by `TransportConfig.queueSize`: `doSendSrtp` calls `iceTransport.send`, then `PacketTransitStats.packetSent`, then returns the buffer to the pool (Relay.kt:324-331, 668-679). Queue drops and exceptions increment the relay-specific counters (Relay.kt:1114-1141).
7. On DTLS handshake completion the relay builds SRTP transformers once (`SrtpUtil.initializeTransformer` with `CryptexConfig.relay`) and distributes them to the transceiver, every relayed endpoint, and every sender (Relay.kt:443-459, 463-486). It also schedules a 30-second check that logs a metric if the relay message transport never connects (Relay.kt:451, 875-888).
8. SSRC associations: `LocalSsrcAssociation` when the endpoint id is a known relayed endpoint, else `RemoteSsrcAssociation` (Relay.kt:655-666) — the mirror of Endpoint.onNewSsrcAssociation.
9. Relayed RTCP always notifies with `external = true`, and the relay registers its listener with `external = true`; the notifier never delivers an external notification to an external listener, which prevents relay-to-relay echo loops (Relay.kt:278-288, 952-958; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]). Fan-out collects every SSRC in the compound (SR/RR report blocks, SDES chunks, BYE ssrcs, FIR media sender SSRCs) and calls once per owning endpoint or sender, minus the origin (Relay.kt:907-950).
10. Transport signaling: `setTransportInfo` applies DTLS fingerprints, the setup attribute, cryptex negotiation, and starts ICE; an advertised `WebSocketPacketExtension` URL triggers the relay's client dial (Relay.kt:520-544). `describeTransport` advertises ICE+DTLS plus, only when SCTP is unused, either `active=true` (this side is the WebSocket client already) or the relay URL list from `colibriWebSocketServiceSupplier` (Relay.kt:546-583).
11. The colibri WebSocket password is generated once per relay and compared by plain equality on incoming dials (Relay.kt:205-212, 896-902; [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]).
12. SCTP/datachannel is the media-plane-independent fallback channel: gated on `SctpConfig.enabled` (Relay.kt:174, 493-499), transport connected after DTLS when this side is CLIENT (Relay.kt:452-457, 501-512), datachannel messages queued on `incomingDataChannelMessagesQueue` to avoid holding the SCTP socket lock (Relay.kt:339-354, 1175-1187).
13. On relay transport connect, the relay re-signals `SourceVideoTypeMessage` for every non-CAMERA source of local endpoints and of relayed endpoints from other meshes (Relay.kt:686-703). Incoming `SourceVideoTypeMessage` updates the relayed endpoint and forwards to other meshes (RelayMessageTransport.kt:173-192).
14. Relayed endpoints are managed under `endpointsLock`: add (with SSRC index build), update (SSRC index diff), remove (Relay.kt:717-795). `expire` expires endpoints and senders, notifies the conference, aggregates stats, and tears down transport in a try/catch (Relay.kt:1080-1112).
15. Stats: `incoming/outgoingBitrateBps` and packet rates sum the transceiver stats plus all relayed endpoints or senders (Relay.kt:1006-1024); `updateStatsOnExpire` folds lifetime counters into `VideobridgeMetrics` (Relay.kt:1031-1078).
16. Audio levels from the relay transceiver are a bug indicator ("we shouldn't receive audio levels from the local transceiver"); the handler warns and returns false (Relay.kt:1236-1242). Bandwidth-estimation events are ignored (Relay.kt:1247-1250).

## Rust design

One `Relay` struct per (conference, remote bridge), owned by the conference's relay map and addressed by relay id. See [Relay-notes.md](Relay-notes.md) for the full design; the shape:

- Transport: reuse the endpoint `IceTransport`/`DtlsTransport` modules unchanged; the relay differs only in unique-port mode and cryptex profile. SRTP transformers are built once and shared read-only (`Arc`) with the relayed endpoints and senders (fact 7).
- Packet routing: the `endpointsBySsrc` index becomes a `DashMap`-style concurrent map or, better, part of the conference router task; per-packet `synchronized(endpointsLock)` disappears (fact 3, S3 below). The SRTP send queue becomes a bounded `tokio::mpsc` task per relay (R-mx-006); the queue error counters stay as metrics with the same names (fact 6).
- The "no BWE across relays" rule stays: the port filters `transport-cc`/`abs-send-time` extensions at signaling (fact 1) and never wires a transport-cc engine into the relay send path.
- RTCP external-flag fan-out keeps an enum of notifier listeners with an `external` bit, porting `RtcpEventNotifier` semantics exactly (fact 9). This is the loop guard for cascades; losing it breaks multi-bridge conferences (docs/06-topology.md row 20).
- SCTP is behind a config flag exactly as upstream; the `colibri-relay-ws` WebSocket client is the primary channel (R-mx-005), and its URL/password handling lives in [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayMessageTransport.kt]].
- Decision: port. Rust removes the Endpoint/Relay duplication upstream complains about in the TODO at Relay.kt:123 by extracting a shared `BridgeLink` transport core, but the wire behavior stays identical.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: one `RelayedPacketInfo` plus the pooled buffer on receive (Relay.kt:396-404); none on the send path (buffer returned to pool, Relay.kt:673).
2. Copies: zero. The buffer moves pool-to-socket (S1 discipline holds).
3. Locks per item: `getEndpointBySsrc` takes `endpointsLock` per inbound packet (Relay.kt:869, 613-635), and `send` may take `senders`' lock (Relay.kt:797-798). Both are per-packet lock acquisitions on the media path; remove them (S3).
4. Syscalls: one `iceTransport.send` per packet (Relay.kt:671). Batching belongs to the single-port UDP listener layer (S2), not here.
5. At 10x scale: the single `endpointsLock` guards every relayed endpoint and the SSRC map for all relays of a conference; it is the first thing to break under load. Queue sizes bound backpressure.
6. Applied: S1 (pool discipline), S3 (lock-free routing). No timers, crypto, or JSON on this path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Lock-free SSRC-to-endpoint routing (per-relay sharded map or router-task ownership) | Removes 1-2 lock acquisitions per relayed packet | low | Checklist item 3: the lock defends a read-mostly map (S3) |
| One bounded `mpsc` send task per relay replacing `PacketInfoQueue` | Same ordering, no pooled-thread polling; predictable latency | low | Checklist item 3: keep queue-size backpressure semantics identical (R-mx-006) |
| Share SRTP transformers by `Arc` instead of per-transceiver copies | Removes per-relay-endpoint transformer duplication at setup | low | Transformers are immutable after handshake (Relay.kt:463-486); zero per-packet cost |

## Tests and fixtures

Upstream has no unit test for `Relay` itself (only `jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt`); `decision: port` with tests covered by fixtures instead. Required fixtures: a `colibri-relay-ws` message trace between two bridges (docs/04-protocol-reference.md relay catalog), an RTCP compound with SR report blocks and a BYE to exercise `getRtcpSsrcs` fan-out, and a colibri2 `<relay>` create with transport. Risk is high because a broken external-flag or mesh-id rule silently corrupts cascaded conferences.

## Open questions

1. Does any path register an RTCP listener on a relay notifier after media starts (the notifier is copy-on-write; late registration changes cost)? resolved: no — all `addRtcpEventListener` callsites run at construction/setup time (grep of jvb/src/main and jitsi-media-transform/src/main finds registration only in constructor paths, e.g. Relay.kt:278-288 where the relay registers its own listener with `external = true`), so no late-registration path exists and the copy-on-write cost concern is theoretical.
2. `describeTransport`'s TODO (Relay.kt:552-554): whether relay WebSocket advertisement should depend on `videobridge.websockets.enabled`; port the current unconditional behavior until then. blocked: product decision recorded by the bridge team (upstream TODO, Relay.kt:552-554) — no static source answers it; port the unconditional advertisement until the decision lands.
