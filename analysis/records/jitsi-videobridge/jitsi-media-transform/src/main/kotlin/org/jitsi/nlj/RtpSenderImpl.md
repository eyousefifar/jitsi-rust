---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt
lang: kt
loc: 391
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, RTCP, SRTP, transport-cc, RTX, NACK, RED, PLI]
rust_crates: [tokio, bytes]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/SentRtcpStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/QueueMetrics.kt]]"
---
## Purpose

`RtpSenderImpl` is the outgoing half of a transceiver. It builds three ordered node pipelines (RTP, RTX, RTCP), the transport-cc bandwidth estimation engine, the retransmission cache, the keyframe requester, and the probing sender, and it drains an ordered packet queue through them. It implements the outbound path of docs/02-media-plane.md#4.5.

## In the system

Only `Transceiver` constructs it, passing the sender executor, background executor, shared stream store, and `getMidBySsrc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:117-126). Tests build it through `SenderFactory` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt:44-53). The abstract contract it fulfills is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]. Its output goes to the `PacketHandler` set by `onOutgoingPacket` (RtpSenderImpl.kt:266-268); `Endpoint` points that at the transport (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:329 and preProcess wiring).

## Behavior notes

1. Ingress is a `PacketInfoQueue` ("rtp-sender-incoming-packet-queue") bound to `jmt.transceiver.send.queue-size`, drained on the sender executor by `handlePacket` (RtpSenderImpl.kt:104-109, 378-390). The default is 1024; the config comment sizes it at about 445 ms in a 100-participant call fed at 2300 pps (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:188-201). When `running` is false, `doProcessPacket` and `handlePacket` return the buffer to `BufferPool` instead of processing (RtpSenderImpl.kt:254-261, 309-321).
2. `handlePacket` demuxes on packet type: `RtcpPacket` takes `outgoingRtcpRoot`, everything else `outgoingRtpRoot` (RtpSenderImpl.kt:309-317).
3. The transport-cc engine is chosen from `BandwidthEstimatorConfig.engine`: `GoogleCc` builds `ClassicTransportCcEngine` over `GoogleCcEstimator`; `GoogleCc2` builds `GoogCcTransportCcEngine` whose probing callback calls `probingDataSender.sendProbing`. It is started at construction (RtpSenderImpl.kt:121-134). This implements the engine-selection rule of docs/02-media-plane.md#5 item 2 (R-mx-003).
4. RTP pipeline order: pre-processor hook, `AudioRedHandler`, `HeaderExtStripper`, `PacketCacher`, `AbsSendTime`, `MidStamper`, stats tracker, `TccSeqNumTagger`, `HeaderExtEncoder`, pcap observer, `SrtpEncryptNode`, packet-stream stats, optional `PacketLossNode`, termination (RtpSenderImpl.kt:171-188). This matches docs/02-media-plane.md#4.5.
5. `MidStamper` sits right after `AbsSendTime` because the RTX pipeline rejoins the main pipeline there, so media and retransmissions both get the mid stamped (RtpSenderImpl.kt:177-179, 190-194).
6. The RTX pipeline is `RetransmissionSender` into `AbsSendTime`. `NackHandler` gets the packet cache plus that root and subscribes to RTCP events; the transport-cc engine also subscribes there (RtpSenderImpl.kt:190-198).
7. RTCP pipeline order: pre-processor, `KeyframeRequester`, `SentRtcpStats`, an inline "RTCP sender ssrc setter" node, `RtcpSrUpdater`, pcap observer, an observer notifying `rtcpEventNotifier` of sent RTCP, `SrtcpEncryptNode`, packet-stream stats, optional `PacketLossNode`, termination (RtpSenderImpl.kt:201-233).
8. The sender-ssrc setter stamps `localVideoSsrc` into any RTCP packet whose sender SSRC is zero (RtpSenderImpl.kt:209-216). The upstream TODO questions this catch-all design (RtpSenderImpl.kt:205-208). `localVideoSsrc`/`localAudioSsrc` come from `SetLocalSsrcEvent` (RtpSenderImpl.kt:111-112, 335-344).
9. The termination consumer forwards to the outgoing handler, or drops the packet and returns its buffer when no handler is set (RtpSenderImpl.kt:150-160).
10. `ProbingDataSender` reuses the packet cache for cached-packet probing, the RTX root for RTX probing, and `AbsSendTime` for garbage probing (RtpSenderImpl.kt:235-242). `sendProbing` delegates to it (RtpSenderImpl.kt:263-264).
11. `onRttUpdate` fans out to the NACK handler, keyframe requester, and transport-cc engine (RtpSenderImpl.kt:245-249).
12. `handleEvent` applies local-SSRC events, then walks every node backwards with `NodeEventVisitor` from the termination node, then forwards to the probing sender (RtpSenderImpl.kt:335-347).
13. Lifecycle: `stop()` clears `running`; `tearDown()` walks nodes backwards with `NodeTeardownVisitor`, closes the queue, disables pcap (RtpSenderImpl.kt:363-372).
14. Debug-only packet loss is configurable at `jmt.debug.packet-loss.outgoing` and inserted as a conditional node (RtpSenderImpl.kt:165-167, 386-390). `Features.TRANSCEIVER_PCAP_DUMP` toggles the pcap writer (RtpSenderImpl.kt:289-303).
15. Queue entry/exit events are recorded per packet for the packet timeline (RtpSenderImpl.kt:256, 310, 381-382); `PacketInfo.addEvent` is a no-op when no timeline is attached (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:221).

## Rust design

`RtpSender` struct in `bridge::pipeline` (docs/07-rust-port-architecture.md#3). The three pipelines become an enum `OutboundPipeline { Rtp, Rtx, Rtcp }` over a common `Node` trait chain, or three explicit structs; keep the node order of facts 4-7 exactly — the RTX rejoin point after `AbsSendTime` is observable on the wire (mid presence on retransmissions, fact 5).

- The queue becomes one bounded `tokio::mpsc` drained by the endpoint task (R-mx-006, docs/07-rust-port-architecture.md#4 item 2). Capacity defaults to 1024, matching fact 1's config. When stopped, buffers go back to the pool — in Rust, dropping the pooled `bytes::BytesMut` handle does this by construction (S1).
- The transport-cc engine becomes a trait object `Box<dyn TransportCcEngine>` selected at build time from config, keeping both backends (R-mx-003; docs/02-media-plane.md#5). str0m supplies transport-cc parsing; the GoogCC estimator ports per docs/07-rust-port-architecture.md#3.3.
- The RTCP sender-ssrc catch-all stays for parity but is isolated in one small node so it can be replaced per-producer later (fact 8's TODO).
- `preProcesor` stays a plain closure field; `Endpoint`'s bitrate controller hook depends on it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:329).
- Event fan-out (fact 12) becomes a method that iterates nodes in reverse registration order; node teardown likewise. `NodeEventVisitor`/`NodeTeardownVisitor` need not exist as separate visitor types if each node implements `on_event`/`teardown`.
- The debug `PacketLossNode` is a test-only node left behind a cargo feature.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet this class allocates only queue bookkeeping and (when tracing) timeline events (fact 15); the nodes own their own costs, covered in their records. Copies: none added here; nodes edit in place. Locks: the queue handoff is the only synchronization; one channel send per packet. Syscalls: none (the socket send is in the owner's handler). At 10x scale the queue bound is the backpressure point — an overflowing bounded channel must drop and return buffers exactly like upstream's queue error handler (RtpSenderImpl.kt:169). Techniques: S1, S3, S7 below.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single bounded mpsc drained by the endpoint task instead of PacketInfoQueue on a shared executor | Removes a thread handoff per packet and pool contention at 100+ endpoints | low | Only ordering matters for correctness, which one task gives by construction (docs/10#2 S3, R-mx-006) |
| Pooled buffer handles whose Drop returns them to the pool | Buffer returns on every drop path (stopped, no handler, queue overflow) become free | low | Upstream must remember `BufferPool.returnBuffer` at each site (RtpSenderImpl.kt:259, 319; PacketInfoQueue.kt:34-36); Rust ownership makes it automatic (docs/10#2 S1) |
| One timer wheel for transport-cc engine, keyframe budgets, and probing | Fewer wakeups per second per endpoint | medium | Upstream runs three background-executor timer sources (facts 3, 10-11); str0m timer callbacks batch them (docs/10#2 S7) — budget semantics must stay exact |

## Tests and fixtures

Port the sender-side harnesses: `module_tests/RtpSenderHarness.kt` and `module_tests/EndToEndHarness.kt` (SRTP-encrypted send, verified against `SrtpTransformerFactory` test data), plus the per-node tests under `src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/` and `rtp/AudioRedHandlerTest.kt`, which exercise this pipeline through `SenderFactory`. Fixtures: the PCAP files under `rtp/` that the harnesses read. No dedicated `RtpSenderImplTest` exists upstream; the harness is the gate. Risk: medium requires the fixture set above.

## Open questions

1. Whether `GoogCcTransportCcEngine`'s probing callback signature (dataSize + probingData) maps onto str0m's pacing API without an adapter. resolved: an adapter is required but the concepts map 1:1 — str0m's pacer exposes `start_probe(ProbeClusterConfig)`, `active_cluster() -> TwccClusterId` and `register_send(now, DataSize, MidRid)` (reference/str0m/src/pacer/mod.rs:26-50, 98), and its `PacerReason::{Probe1, Probe2, Padding, Paced}` (src/pacer/mod.rs:144-163) replaces the Kotlin (dataSize, probingData) callback: the engine's per-send `sendProbing(dataSize, probingData)` becomes pacer-enqueued packets tagged with the cluster id carried in `probingData` (see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.md, corpus complete).
