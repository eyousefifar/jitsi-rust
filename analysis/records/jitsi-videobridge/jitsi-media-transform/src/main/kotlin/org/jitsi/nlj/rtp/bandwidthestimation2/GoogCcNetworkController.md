---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt
lang: kt
loc: 817
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, RTCP, remb]
rust_crates: []
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
---
## Purpose

The GoogCC2 brain: it owns all sub-estimators, consumes the controller messages, and emits target-rate, pacer, and probe updates. It is the WebRTC `goog_cc_network_control` shape with field trials defaulted (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt:44-50). A detailed per-callback walkthrough lives in `GoogCcNetworkController-notes.md` next to this record.

## In the system

Created only by `GoogCcNetworkControllerFactory` (GoogCcFactory.kt:38-41). Driven exclusively through `NetworkControllerInterface` by `GoogCcTransportCcEngine`, which supplies feedback, loss, RTT, and sent-packet events and consumes the updates (GoogCcTransportCcEngine.kt:61-72, 81-87, 96, 180, 218, 246-257). The non-concurrency contract comes from the interface (NetworkController.kt:46-51). docs/02-media-plane.md:163-169 makes this stack the delay-based estimator of R-mx-003 and the estimate source for the R-mx-004 allocator threshold. Note the name clash: the classic-era `org.jitsi_modified...sendsidebandwidthestimation.SendSideBandwidthEstimation` (linked record) is a different, older class; the bwe2 `SendSideBandwidthEstimation.kt` is the one owned here.

## Behavior notes

1. Composition: `ProbeController`, optional `CongestionWindowPushbackController`, `SendSideBandwidthEstimation`, `AlrDetector`, `ProbeBitrateEstimator`, `DelayBasedBwe` (min bitrate 5 kbps), `AcknowledgedBitrateEstimator` (GoogCcNetworkController.kt:700-713; BweDefines.kt:31).
2. Fixed strategy flags: `safeResetOnRouteChange = false`, `safeResetAcknowledgedRate = false`, `useMinAllocatableAsLowerBound = true`, `limitProbesLowerThanThroughputEstimate = true`; `packetFeedbackOnly` comes from config (GoogCcNetworkController.kt:693-697).
3. Seeds: `lastLossBasedTargetRate = config.constraints.startingRate!!` (non-null required, NetworkController.kt:33-38); pushback and stable rates copy it; loss state starts `kDelayBasedEstimate`; fraction loss starts 0; RTT starts `MAX_DURATION`; pacing factor defaults 2.5 (GoogCcNetworkController.kt:732-742, 747-748, 756).
4. `onProcessInterval` consumes the deferred `initialConfig` on the first tick (constraints, pacing rates, ALR flags, allocated-bitrate probes), then per tick: pushback pacing queue, `bandwidthEstimation.updateEstimate`, ALR start time to probe controller, probe processing, congestion-window update (GoogCcNetworkController.kt:102-145).
5. `onTransportPacketsFeedback` is the main path: empty-report guard, RTT math over received-with-send-info feedback, a 32-entry `feedbackMaxRtts` window, ALR-end detection, acknowledged bitrate, probe bitrate with the 0.85-throughput clamp, `delayBasedBwe.incomingPacketFeedbackVector`, then `updateDelayBasedEstimate` after any `setSendBitrate`, loss-based update, overuse-recovery probe request, congestion-window update (GoogCcNetworkController.kt:300-453, 762).
6. In `packetFeedbackOnly` mode the controller derives loss itself: it counts feedback packets versus not-received ones and pushes `updatePacketsLost` every `kLossUpdateInterval` = 1 s; it also feeds mean RTT and min feedback RTT into the estimators (GoogCcNetworkController.kt:334-368, 747-749).
7. The acknowledged-rate clamp of fact 5 raises a probe estimate to at most `min(delayBasedBwe.lastEstimate(), acknowledgedBitrate * 0.85)` so a bad probe never forces a drop below throughput (GoogCcNetworkController.kt:392-402).
8. `maybeTriggerOnNetworkChanged` emits a `TargetTransferRate` only when one of six cached fields changed: loss-based target, loss-based state, fraction loss, RTT, pushback target, stable target. It also feeds the ALR detector and requests probes with a `BandwidthLimitedCause` derived from loss state, RTT limit, and delay-detector state (GoogCcNetworkController.kt:478-550, 766-795).
9. Pacing rates: `pacingRate = max(minTotalAllocatedBitrate, lastLossBasedTargetRate) * pacingFactor`; padding rises to the loss-based target only in `kIncreaseUsingPadding` and is capped by the pushback rate (GoogCcNetworkController.kt:552-568).
10. `onSentPacket` feeds the ALR detector per packet, marks the acknowledged estimator ALR state, initializes propagation RTT to zero on the first packet, and forwards to the bandwidth estimation (GoogCcNetworkController.kt:171-191).
11. Constraint clamping: `minDataRate = max(minTargetRate, 5 kbps)`, raised by `minTotalAllocatedBitrate` under `useMinAllocatableAsLowerBound`; max below min and start below min are warned and raised (GoogCcNetworkController.kt:238-254).
12. `onNetworkRouteChange` always rebuilds the acknowledged, probe, and delay-based estimators, resets the send-side estimation and probe controller, and re-applies constraints — even though `safeResetOnRouteChange` is false, only the bitrate carry-over is skipped (GoogCcNetworkController.kt:68-100).
13. Congestion window: `dataWindow = lastLossBasedTargetRate * (minFeedbackMaxRtt + queueMs)`, floored at 2 x 1500 bytes, averaged with the previous window when one exists (GoogCcNetworkController.kt:285-298).
14. `getNetworkState` assigns `targetRate` twice: the `dropFrameOnly` branch at lines 464-468 is dead because line 470 assigns `lastPushbackTargetRate` unconditionally. Port the observable behavior (pushback rate always wins), not the dead branch (GoogCcNetworkController.kt:455-476).
15. `CongestionWindowConfig` defaults: `queueSizeMs = 350`, `minBitrateBps = 30000`, `dropFrameOnly = true`; pushback needs both queue size and min bitrate set (GoogCcNetworkController.kt:799-817).
16. `StatisticsSnapshot` is a Jitsi addition modeled on `goog_cc_printer`: it exposes AIMD state, trendline internals, acknowledged rate, loss ratio, and ALR state as JSON and time-series fields (GoogCcNetworkController.kt:570-691).

## Rust design

One `GoogCcNetworkController` struct implementing the `NetworkController` trait from the NetworkController.kt record; sub-estimators are fields owned by value. No `Arc`, no locks: the engine task is the only caller (R-mx-006).

- Replace the `last*` cached-field block with a `LastState` struct and derive `PartialEq` for the change detection of fact 8; the comparison order must stay field-for-field.
- `feedbackMaxRtts` becomes a fixed `[i64; 32]` ring buffer, matching the window of fact 5 with zero allocation.
- Sentinels (`MAX_DURATION`, `Instant.MIN/MAX`, nullable fraction loss) become `Option` per the NetworkTypes.kt record; fact 3's `!!` becomes a constructor that takes `starting_rate: Bandwidth` by value.
- The dead branch of fact 14 is dropped; the port always uses the pushback rate in `get_network_state`. Document this in the port's test as the observable contract.
- Message types come from the NetworkTypes.kt record with iterator adapters, so fact 5's four filtered/sorted list walks cost nothing.
- `getStatistics` maps to `tracing` fields plus a typed snapshot struct for `/colibri/stats` parity (fact 16); keep the JSON field names.
- Everything is deterministic given the message sequence, which the test fixture proves (GoogCcNetworkControllerTest.kt:78-116). No clocks inside: time arrives in messages.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per feedback report: the Kotlin filtered/sorted lists of fact 5 (NetworkTypes.kt:193-199) dominate; the Rust design removes them (see the NetworkTypes.kt record). Update structs carry small `Vec`s of probe configs.
2. Copies: no packet data passes through here, only metadata.
3. Locks: none inside; the non-concurrency contract makes ownership the mechanism (NetworkController.kt:46-51).
4. Syscalls: none.
5. At 10x scale: per-endpoint work is one pass over the feedback vector plus arithmetic per 25 ms tick. 500 endpoints is well within budget once the per-report allocations are gone.
6. Techniques: S1 discipline (allocation-free feedback walk) and S7 (the 25 ms tick comes from the engine's single timer, see the GoogCcTransportCcEngine.kt record).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed 32-entry ring buffer for feedback max RTTs | Zero allocation on the RTT window path | low | Bounded window known at compile time; heap queue buys nothing (docs/10#5 item 1) |
| Derive `PartialEq` change detection instead of six hand-written comparisons | No gain; prevents drift of fact 8's trigger | low | The trigger set is the wire-visible rate-update contract (R-mx-004); mechanical equality removes transcription risk |

## Tests and fixtures

Port `GoogCcNetworkControllerTest.kt` (291 lines). Its `NetworkControllerTextFixture` builds the controller through the factory, and `packetTransmissionAndFeedbackBlock` drives send/feedback/process cycles to a final target bitrate (GoogCcNetworkControllerTest.kt:57-116, 118-130). The fixture takes a `GoogCcFactoryConfig`, so feedback-only mode is testable. Pure logic; no wire fixtures needed for the unit gate. The engine-level integration fixture is owned by the GoogCcTransportCcEngine.kt record.

## Open questions

1. Whether any Jitsi deployment runs `feedbackOnly = true` (REMB-less, loss-from-feedback mode of fact 6). The engine always constructs the factory with defaults (GoogCcTransportCcEngine.kt:343). Port fact 6 for parity. resolved: no in-tree path can set it — `feedbackOnly` defaults to false in `GoogCcFactoryConfig` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt:30) and no constructor outside GoogCcFactory.kt passes a non-default value (grep of jitsi-media-transform and jvb main trees), so only a source patch could enable it; externally patched deployments are unknowable statically.
2. The exact interplay when `updateLossBasedEstimator` receives `result.delayDetectorState` (GoogCcNetworkController.kt:422-427) belongs to the LossBasedBweV2 and DelayBasedBwe records. resolved: there is no interplay to settle — `DelayBasedBwe` sets it from the trendline detector (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt:197), it is passed to `SendSideBandwidthEstimation.updateLossBasedEstimator`, and that parameter is never read (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt:458 is its only occurrence), so the ordering question is moot; LossBasedBweV2 is updated only via packetFeedbacks/delayBasedLimit/inAlr (SendSideBandwidthEstimation.kt:460-466). See analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.md (corpus complete).
