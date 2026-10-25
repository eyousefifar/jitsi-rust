---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt
lang: kt
loc: 371
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, RTCP, remb]
rust_crates: [tokio]
perf_items: 3
tests_to_port: []
fixtures_needed: ["rtcp/transport-cc-feedback"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]"
---
## Purpose

The GoogCC2 engine: it adapts the `NetworkControllerInterface` state machine to the bridge's send pipeline. It feeds transport-cc feedback, RTCP loss reports, and sent-packet events into `GoogCcNetworkController`, fans rate updates out to bandwidth listeners, and drives bitrate probing. It is loosely based on WebRTC `rtp_transport_controller_send` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:45-50).

## In the system

`RtpSenderImpl` constructs it when `jmt.bwe.estimator.engine` is `GoogleCc2`, passes a `sendProbing` lambda over its `probingDataSender`, and starts it immediately; the classic engine covers the `GoogleCc` choice (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:121-134; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt:8-12, 35-38). `TccSeqNumTagger` calls `mediaPacketTagged` when it stamps a transport-cc sequence number and `mediaPacketSent` from the packet's send callback (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:55-57). RTCP arrives through the `RtcpListener` base (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt:26). Rate updates flow to bandwidth listeners registered by `RtpSenderImpl` (RtpSenderImpl.kt:329-334). This engine is the bridge half of R-mx-003 and feeds the allocator threshold semantics of R-mx-004.

## Behavior notes

1. It builds one controller via the static `GoogCcNetworkControllerFactory` with `TargetRateConstraints(atTime = now, startingRate = initBw, maxDataRate = maxBw, minDataRate = minBw)` from `BandwidthEstimatorConfig` (GoogCcTransportCcEngine.kt:60-72).
2. Every public entry point is `@Synchronized`: RTT update, RTCP receive, packet tagged, packet sent, statistics, listener add/remove, start, stop (GoogCcTransportCcEngine.kt:80-87, 89, 185, 202, 223, 232, 237, 242, 263).
3. Transport-cc feedback: `feedbackAdapter.processTransportFeedback` converts the RTCP packet; on success the controller gets `onTransportPacketsFeedback`, the update is processed, and each packet feedback notifies loss listeners, using `previouslyReportedLost` to emit recovered-loss and new-loss events (GoogCcTransportCcEngine.kt:91-109).
4. REMB packets are ignored on purpose: a comment says spurious REMB must be dropped and real REMB belongs to `RembHandler`; the controller call is commented out (GoogCcTransportCcEngine.kt:111-122).
5. SR/RR report blocks feed `onReport`: per-SSRC `LossReport` state computes extended-sequence and cumulative-lost deltas; it emits `TransportLossReport` only when the packet delta is non-zero and at least one packet was received (GoogCcTransportCcEngine.kt:124-183).
6. `mediaPacketTagged` registers the packet with the feedback adapter using `DataSize.ZERO` overhead (TODO in source), offers non-probe packets to the prober, and schedules probing (GoogCcTransportCcEngine.kt:185-200).
7. `mediaPacketSent` wraps the transport-cc sequence as a `SentPacketInfo` with `includedInAllocation = includedInFeedback = true`, converts it through `feedbackAdapter.processSentPacket`, and pushes `onSentPacket` to the controller (GoogCcTransportCcEngine.kt:202-221).
8. `start` sends `onNetworkAvailability(true)` and one `onProcessInterval`, then schedules the process task at the factory interval (25 ms); the timer re-acquires the engine monitor per tick (GoogCcTransportCcEngine.kt:242-261; GoogCcFactory.kt:43-46).
9. `stop` disables the prober and cancels the probe and process tasks (GoogCcTransportCcEngine.kt:263-269).
10. `processUpdate` notifies bandwidth listeners on target-rate changes; congestion window and pacer config updates are logged and discarded, with source TODOs questioning the effect on the estimator (GoogCcTransportCcEngine.kt:271-285).
11. Probe clusters from updates go to `bitrateProber.createProbeCluster` followed by `maybeScheduleProbing` (GoogCcTransportCcEngine.kt:286-293).
12. `maybeScheduleProbing` keeps at most one outstanding probe task; the task grabs the current cluster, sends `recommendedMinProbeSize` through the `sendProbing` callback, reports bytes, and reschedules (GoogCcTransportCcEngine.kt:311-340).
13. The companion exposes GoogleCc2 defaults consumed by `BitrateCalculator` for the receive-side rate tracker (GoogCcTransportCcEngine.kt:342-356; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:236, 252).
14. The statistics snapshot combines the feedback adapter's stats with the controller's; `unmatchedFeedback` surfaces adapter reports that matched no send history (GoogCcTransportCcEngine.kt:359-370; TransportCcEngine.kt:70-78).

## Rust design

Keep the split: a `GoogCcEngine` owned by the endpoint's sender task, wrapping the pure `GoogCcNetworkController` (its record) plus `TransportFeedbackAdapter` and `BitrateProber` (their records).

- Concurrency: replace the single monitor of fact 2 with task ownership. The sender task is the only mutator; the 25 ms tick and the probe task become messages on the same task's timer stream (R-mx-006; docs/07-rust-port-architecture.md#4). This keeps ordering between packet-sent and feedback events without locks.
- Timers: facts 8 and 12 become one interval stream plus a `next_probe_at: Option<Instant>` checked on each wakeup, matching the S7 single-timer-wheel rule (docs/10-performance-playbook.md#2). No dedicated OS timer per endpoint.
- Keep fact 4 verbatim: drop REMB here; REMB handling belongs to the receive-side `RembHandler` path (docs/02-media-plane.md:166).
- Keep fact 10 verbatim: log-and-discard congestion window and pacer config. Record the source TODO as a port risk rather than inventing pacing.
- The `sendProbing` callback becomes a method on the sender context or a bounded channel; the return value is the bytes actually sent (fact 12).
- `BandwidthListener` lists become `tokio::sync::watch` channels: one rate per endpoint, many watchers, no per-update fan-out loop (fact 10's listener loop runs per rate change).
- Statistics: keep the JSON shape of fact 14 for `/colibri/stats` parity, including `unmatchedFeedback` as the feedback-starvation marker (TransportCcEngine.kt:70-78).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per sent packet: fact 7 builds a `SentPacketInfo` plus nested `PacketInfo` per packet; fact 6 registers a history entry per packet (adapter-owned). The Rust port makes the sent-packet event a stack struct and pushes it into the adapter in one call.
2. Copies: the packet itself is not copied; only metadata. Keep it that way.
3. Locks: one monitor acquire per sent packet, per feedback report, and per 25 ms tick (fact 2). Task ownership removes all of them.
4. Syscalls: none directly; the probing path writes through the caller's socket callback.
5. At 10x scale (500 endpoints): 500 monitors, 500 scheduled tasks at 25 ms, and 500 probe tasks. The wakeups alone are 20k/s; a shared timer wheel and per-task ownership keep this flat.
6. Techniques: S3 (channel/task handoff), S7 (one timer wheel), S1 discipline on the adapter path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the engine monitor with sender-task ownership | Removes one lock acquire per sent packet and per feedback report | low | Per-endpoint ordered processing already serializes these events (R-mx-006); the lock defends against nothing (docs/10#2 S3) |
| One timer stream for the 25 ms process tick and probe scheduling | Removes two scheduled-executor tasks per endpoint; batches wakeups | medium | 500 endpoints x 40 Hz of timer wakeups is scheduler load with no work per tick; a single wheel amortizes it (docs/10#2 S7) |
| Stack-allocated sent-packet events into the feedback adapter | Removes per-packet metadata object churn on the send path | low | The event is short-lived scalar data; heap allocation per packet is pure waste (docs/10#5 item 1) |

## Tests and fixtures

No dedicated engine test exists (no GoogCcTransportCcEngineTest found in jitsi-media-transform/src/test — verified by grep of the test tree). The controller logic is gated by `GoogCcNetworkControllerTest.kt` (controller record) and the adapter by `TransportFeedbackAdapterTest.kt`. The port needs an integration test replaying a captured transport-cc feedback sequence through the engine with a fixed clock; fixture `rtcp/transport-cc-feedback` must exist before the port passes (docs/08-file-analysis-system.md#8). That is also the gate for `decision: port` here: the engine's wiring is otherwise untested upstream.

## Open questions

1. Whether discarding pacer config updates degrades the estimate over time; the source carries a TODO (fact 10). blocked: needs a soak comparison of the upstream engine with time-series logging enabled (GoogCcTransportCcEngine.kt:296-306) — a runtime measurement no static analysis can produce.
2. Whether `DataSize.ZERO` overhead in fact 6 shifts the acknowledged bitrate. The adapter record owns the question. resolved: yes, downward — the adapter records `size = packet.length + overheadBytes` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt:103), and the acknowledged sample fed to the bitrate estimator is that size plus priorUnackedData (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt:42-43), so ZERO overhead under-counts the RTP/UDP/IP header bytes; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.md (corpus complete).
