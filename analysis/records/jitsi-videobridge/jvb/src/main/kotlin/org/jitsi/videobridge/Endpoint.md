---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt
lang: kt
loc: 1322
kind: source
priority: 1
target: bridge
subsystem: control.endpoint
status: done
decision: port
risk: high
requirements: [R-mx-005, R-mx-006, R-mx-007]
touchpoints: ["colibri websocket JSON", "SenderVideoConstraints", "ForwardedSources", "ConnectionStats", "initial-last-n", "RTP"]
rust_crates: [tokio, bytes, tracing]
perf_items: 3
tests_to_port: []
fixtures_needed: ["debug/endpoint-debug-state.json", "rtp/", "colibri-ws/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/DataChannelStack.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/datachannel/protocol/DataChannelPacket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/PacketTransitStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/TransportConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcLimitConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ConnectionStatsConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/CryptexConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeExpireThreadConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketPassword.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
---
## Purpose

`Endpoint` is the concrete local participant. It composes the full per-endpoint media stack: `Transceiver` (RTP/SRTP), `BitrateController` (video allocation), SSRC rewriting caches, ICE + DTLS transports, SCTP/data channels, and the message transport (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:115-430). It implements `PotentialPacketHandler` (wants/send), `SsrcRewriter`, and the encodings-update listener. Deeper per-line material lives in [Endpoint-notes.md](Endpoint-notes.md).

## In the system

Only `Conference.createLocalEndpoint` constructs it (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:867-889). The parent class and its shared state are covered by [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]; the message relay by [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]; the SSRC rewriting engine by [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]] (which already cites this file's `preProcess`/`activate`/`getMidBySsrc` lines). Invariant: this type is the composition root, so its teardown order (Endpoint.kt:1133-1170) must release everything exactly once. Visitor endpoints are hidden sources but may emit PLI/FIR (Endpoint.kt:846-853).

## Behavior notes

This file is heavily cited by sibling records. The facts below link, not re-derive; line numbers verified against the current tree.

1. Receive path: ICE demuxes DTLS vs media; media enters the transceiver receive pipeline whose terminal node calls `handleIncomingPacket`, which stamps `endpointId` and hands the packet to the conference (Endpoint.kt:470-484, 319-325, 846-857).
2. Send path: `send` -> `transceiver.sendPacket`; the per-packet `preProcess` hook applies `BitrateController.transformRtp` (projection) and SSRC rewriting for video/audio/RTCP-SR (Endpoint.kt:949, 329, 337-367).
3. Egress: after ICE becomes writable, outgoing packets enqueue on a bounded `PacketInfoQueue` sized from `TransportConfig`; `doSendSrtp` sends over ICE, counts `PacketTransitStats.packetSent`, and returns the buffer to the pool (Endpoint.kt:221-228, 486-495, 613-625).
4. Keyframes: the BitrateController event `keyframeNeeded` routes through `conference.requestKeyframe(id, endpointId, ssrc)` (Endpoint.kt:268-270); endpoint-side requests delegate to the transceiver's `KeyframeRequester` (Endpoint.kt:883-886, see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]).
5. Consent freshness is mirrored into transceiver packet-IO activity on `consentUpdated` (Endpoint.kt:504-506); last incoming activity feeds `shouldExpire` (Endpoint.kt:880-882, 954-983).
6. SSRC associations arrive per endpoint id; local associations (own id, case-insensitive) use `LocalSsrcAssociation`, others `RemoteSsrcAssociation` (Endpoint.kt:573-584).
7. MID stamping: `getMidBySsrc` is given to the `Transceiver` and consults both caches; the per-packet consumer is `MidStamper` (Endpoint.kt:317, 868-873, see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]).
8. `setInitialLastN` applies only before any receiver constraints arrive (Endpoint.kt:1172-1179; colibri2 extension: [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]).
9. Audio levels flow to the conference on the same thread to avoid a per-packet switch; the conference must not block (Endpoint.kt:1305-1310, see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]]).
10. BWE changes fan out to the bitrate controller, probing, and the periodic `ConnectionStats` sender (Endpoint.kt:1314-1320, 410-427).
11. Visitor handling, transport-info collection (fingerprints, cryptex gate, setup attribute), make-before-break ICE restart, and WebSocket URL advertisement with the endpoint's stable password are detailed in the sidecar, sections 2, 6 (Endpoint.kt:846-853, 787-840, 178-183).
12. `updateStatsOnExpire` folds per-endpoint counters into `VideobridgeMetrics` exactly once, at expire (Endpoint.kt:1074-1110).

## Rust design

One `Endpoint` struct per conference, owned by the conference task registry and addressed by id. Composition: `tokio::task` per endpoint owning a `Transceiver` port, an allocation state machine, and two bounded mpsc channels (R-mx-006): one for decrypted inbound packets, one for outbound SRTP. The Kotlin callback web (inner classes) becomes explicit `enum` events on a single per-endpoint command channel, processed in order, so the "safe unlocked access" caveat at Endpoint.kt:692 disappears by construction. SSRC allocation uses an atomic set or `Mutex<HashSet<u32>>`; keep random masked to 31 bits (Endpoint.kt:938) because rewriting slots are 31-bit SSRCs. Ice/dtls/sctp transports live behind the `IceTransport`/`DtlsTransport`/`DcSctpTransport` records' designs. Expire is an idempotent async shutdown that awaits channel closure in the upstream order. No JSON parsing happens here; message objects arrive as typed enums from `BridgeChannelMessage` ([[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet: one `PacketInfo` receive-side plus queue nodes; pool-backed buffers already reused (Endpoint.kt:477, 619). Copies: ICE demux hands the buffer without copy; DTLS copies deliberately (Endpoint.kt:472-474). Locks: none on the per-packet path inside this file except `getNextSendSsrc` (once per stream, not per packet). Syscalls: one send per packet in `doSendSrtp`; batching is the listener's job (docs/10#2 S2). At 10x scale: the SRTP send queue is the first bottleneck; its drop counter exists precisely for that (Endpoint.kt:1182-1185).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single ordered endpoint task with bounded mpsc replaces the three-thread handoff (IO pool queue + CPU pool transceiver + IO pool send queue) | Fewer cross-thread hops per packet; lower tail latency | medium | Checklist 3: per-item channel ops stay, but two queue hops collapse into one ordered chain (docs/10#2 S3, R-mx-006) |
| Batch the egress syscall: collect drained packets and send via one `sendmmsg` in the ICE/UDP layer | 2-5x packet-rate headroom | low | Checklist 4: one syscall per packet is the scale limit (docs/10#2 S2); keep ordering |
| Keep timeline logging sampled and lazy (`logTimeline` fraction, Endpoint.kt:1220-1225) | Removes per-packet event string building when disabled | low | Checklist 1: trace strings on the hot path are pure waste; preserve the sampled-fraction semantics |

## Tests and fixtures

No dedicated upstream `EndpointTest.kt` exists (checked `jvb/src/test/`). Acceptance therefore rides on integration tests plus the ported collaborator suites: `ConferenceTest.kt`, `SsrcCacheTest.kt`, `EndpointConnectionStatusMonitorTest.kt`, and the transceiver tests. Fixtures: `debug/endpoint-debug-state.json` (the `debugState` shape, Endpoint.kt:1112-1131), `rtp/` for the receive/send traces, `colibri-ws/` for message transport connect and state resync (`endpointMessageTransportConnected`, Endpoint.kt:638-643). Written reason for empty `tests_to_port`: behavior is composition; the unit-able logic already has suites elsewhere.

## Open questions

1. `useRandomSendSsrcs` is a compile-time constant with a debug intent (Endpoint.kt:1235-1238). Decide whether the Rust port keeps a config flag. blocked: product decision in the SsrcCache.md rewriting-slot review — upstream is a hard-coded `true` (Endpoint.kt:1235-1238, consumed at Endpoint.kt:937-938), so parity says keep random SSRCs unconditional; a config flag changes the surface and needs the SsrcCache review to ratify.
2. The static per-class `RecurringRunnableExecutor` (Endpoint.kt:1211) runs probing for all endpoints on one thread. The Rust design should make this a per-bridge timer wheel (docs/10#2 S7). resolved: cadence confirmed — probing runs per endpoint every 15 ms (`videobridge.cc.padding-period`, default 15 ms, PeriodicRunnable; see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.md fact 1, BandwidthProbing.kt:37 and BandwidthProbingConfig.kt:26-31), so the Rust timer wheel fires per endpoint on a fixed 15 ms period with no cross-endpoint ordering dependency.
