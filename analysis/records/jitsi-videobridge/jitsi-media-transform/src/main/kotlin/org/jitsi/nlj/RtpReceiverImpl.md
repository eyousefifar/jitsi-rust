---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt
lang: kt
loc: 358
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-001, R-mx-003, R-mx-006]
touchpoints: [RTP, RTCP, SRTP, transport-cc, REMB, NACK]
rust_crates: [tokio, bytes, str0m]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/QueueMetrics.kt]]"
---

## Purpose

The concrete receive pipeline of a transceiver. It owns one ordered `PacketInfoQueue` serviced on the endpoint executor, and a demuxing node tree that decrypts, parses, terminates, and measures incoming RTP/RTCP, then hands survivors to the configured `packetHandler`. This tree is the reference for the inbound path in docs/02-media-plane.md#4.1 and for `bridge::pipeline` in docs/07-rust-port-architecture.md#4.

## In the system

Constructed by `Transceiver` at Transceiver.kt:128, which passes its executors, the read-only stream information store, and the event handler (class declared at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:61-77); ingress is wired through `setIncomingPacketHandler` (Transceiver.kt:201-202). `Transceiver.setKeyframeCostSupplier` wires `rtpReceiver::getKeyframeCost` into the sender's keyframe budget (Transceiver.kt:165). Survivors flow to `Endpoint.handleIncomingPacket`, which stamps `endpointId`, then to `Conference` routing (docs/02-media-plane.md#4.1). The node classes (each its own later-wave record) are composed here and nowhere else.

## Behavior notes

1. Construction takes: id, RTCP-sender closure, `RtcpEventNotifier`, packet `executor` (blocking queue read + pipeline), `backgroundExecutor` (timers/stats), read-only stream store, `RtpReceiverEventHandler`, logger, diagnostic context (RtpReceiverImpl.kt:80-103).
2. Ingress: `enqueuePacket` adds a timeline event and pushes into `PacketInfoQueue` (capacity from config `jmt.transceiver.recv.queue-size`); when not running, the buffer is returned to the pool instead (RtpReceiverImpl.kt:105-112, 159-165, 293-301). The queue takes ownership of rejected packets and returns their buffers (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt:26-36).
3. The queue handler drains on the executor: `handleIncomingPacket` stamps the exit event and calls `processPacket` (sealed stats wrapper) which calls `doProcessPacket` → `inputTreeRoot.processPacket` (RtpReceiverImpl.kt:278-287; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt:35-45).
4. Tree shape (SRTP branch): PacketStreamStats → PacketLossNode (only when `jmt.debug.packet-loss.incoming` enabled) → RtpParser → audioLevelReader.preDecryptNode → VideoMuteNode → SrtpDecryptNode → TccGeneratorNode → RemoteBandwidthEstimator → audioLevelReader.postDecryptNode → pcap observer → IncomingStatisticsTracker → PaddingTermination → demux on packet type: Audio { silenceDiscarder, audioBitrateCalculator, out }, Video { RtxHandler, DuplicateTermination, RetransmissionRequesterNode, paddingOnlyDiscarder, VideoParser, VideoQualityLayerLookup, videoBitrateCalculator, VlaReaderNode, out } (RtpReceiverImpl.kt:209-261). Matches docs/02-media-plane.md#4.1.
5. SRTCP branch: SrtcpDecryptNode → pcap observer → CompoundRtcpParser → RtcpTermination → out (RtpReceiverImpl.kt:263-273). Demux predicate is `looksLikeRtp` vs `looksLikeRtcp` on the raw packet (RtpReceiverImpl.kt:211-215, 265).
6. The audio-level reader is split pre/post decrypt: the upstream comment says it sits pre-decrypt to read levels before the discard decision and to avoid parsing header extensions twice (RtpReceiverImpl.kt:218-231).
7. Two discarders share the `ResumableStreamRewriter` machinery: `silenceDiscarder(keepHistory=false)` on audio, `paddingOnlyDiscarder(keepHistory=true)` on video (RtpReceiverImpl.kt:126-127; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]).
8. RTCP feedback: `TccGeneratorNode` (transport-cc, R-mx-003) and `RtcpRrGenerator` on the background executor send RRs plus a REMB built by `RemoteBandwidthEstimator` when present (RtpReceiverImpl.kt:115-116, 130-134); `RembHandler` listens for incoming REMB and forwards estimate changes to `eventHandler.bandwidthEstimationChanged` (RtpReceiverImpl.kt:137-143).
9. Activity: `isReceivingAudio/Video` read the audio/video bitrate calculators' `active` flags; keyframe cost comes from `videoBitrateCalculator`; loss listeners attach to the TCC generator (RtpReceiverImpl.kt:150-157).
10. Events fan out to all nodes via `NodeEventVisitor`; stats aggregate three snapshots; force-mute maps to the audio-level reader (audio) and VideoMuteNode (video) (RtpReceiverImpl.kt:308-324).
11. Lifecycle: `stop` clears `running`, stops the RR generator and the retransmission requester; `tearDown` visits all nodes with `NodeTeardownVisitor`, closes the queue, disables pcap; `onRttUpdate` forwards to the REMB estimator (RtpReceiverImpl.kt:342-357).
12. The pipeline termination node drops to `packetDiscarded` (buffer returned) when no `packetHandler` is set (RtpReceiverImpl.kt:185-195).

## Rust design

This maps onto `bridge::pipeline`'s receive stage list on the per-endpoint tokio task (docs/07-rust-port-architecture.md#4, R-mx-006):

- The `PacketInfoQueue` + executor becomes the endpoint's bounded `tokio::mpsc<PacketInfo>` (docs/10-performance-playbook.md#2 S3); the drain loop is the task body. Queue size stays configurable, defaulting to upstream's `jmt.transceiver.recv.queue-size` value (resolve constant at port time).
- The node tree becomes a flat ordered list of stages plus two demux points implemented as `match` on `PacketInfo.kind` (docs/10#2 S4: parse once into the borrowed view; SRTP decrypt mutates in place inside the pooled buffer). Conditional nodes (packet-loss, pcap) are flags checked inline, not heap-allocated nodes.
- SRTP/SRTCP decryption goes through the `bridge::transport` str0m boundary (docs/07#3.1); the "disable replay check" rule (R-mx-001) is a property of that stage and must be asserted in its tests.
- RTCP generation (RR, REMB) runs from the same task on a timer tick (S7: batch per tick), sending through the endpoint's outbound RTCP path, not the media queue.
- Teardown drops the task after draining; buffer returns happen in `Drop for PacketInfo` (see the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] record).

Change from upstream that is safe: no visitor indirection (`NodeEventVisitor`/`NodeDebugStateVisitor`) — events and debug-state walk the same static stage list directly. Observable behavior (which stage sees which event, which stats appear in debug state) is preserved by keeping the stage order identical to facts 4-5.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates per packet: timeline events (when enabled), node-chain dispatch objects, RTX untwining reparses; the static stage list plus pooled buffer drives it to zero in steady state. (2) Upstream copies on every re-type and on decrypt headroom; in-place decrypt + variant kind removes them (S4). (3) One queue handoff per packet (unavoidable, R-mx-006) and no locks once single-task. (4) Syscalls stay in the socket layer; batching belongs to the transport (S2). (5) At 10x scale the first walls are per-packet allocation and the visitor walk. (6) S1, S3, S4 apply directly.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static stage list instead of polymorphic node tree | Removes a virtual dispatch and aggregation-key lookup per stage per packet | medium: debug-state aggregation must be rebuilt from the list | docs/10#2 S1/S3: stage set is fixed at construction; dynamic dispatch buys nothing per packet |
| In-place SRTP decrypt inside the pooled buffer with headroom | Removes one full-buffer copy per packet vs re-wrap after decrypt | low | docs/10#2 S4: upstream already leaves `BYTES_TO_LEAVE_AT_END_OF_PACKET` for the auth tag |
| Demux by parsed `PacketKind` instead of `looksLikeRtp/Rtcp` byte sniffing plus instanceof chain | Removes double classification (byte test then type test) per packet | low | docs/10#5 item 2: classify once at parse, then match on the variant |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt` — it asserts zero new buffer allocations across the receive path, which gates the S1/S4 design. The module harness `RtpReceiverHarness.kt` drives full-pipeline replay and should be ported as the Rust test harness. Fixtures: RTP/SRTCP sample streams under `rtp/` (audio with levels, video simulcast with RTX and padding, compound RTCP) replayed through the pipeline; `risk: high` requires at least these.

## Open questions

- Default value of `jmt.transceiver.recv.queue-size` (read from reference.conf at port time; record here when extracted).
- Whether `PacketLossNode` (debug fault injection) is worth porting at all; if dropped, that is a `decision` note for its own record, and the conditional in fact 4 disappears.
