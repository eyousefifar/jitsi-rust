---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt
lang: kt
loc: 595
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, REMB]
rust_crates: [tracing]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]"
---

## Purpose

This is the bwe2 (GoogleCc2) variant of send-side bandwidth estimation: a Kotlin port of libwebrtc `send_side_bandwidth_estimation` (Chromium 138, branch-heads/7204) that merges four limits — loss-based (via the embedded `LossBasedBweV2`), delay-based, receiver (REMB), and configured min/max — into one target rate, and tracks link capacity. It also contains two helper classes, `LinkCapacityTracker` and `RttBasedBackoff` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt:43-117).

Disambiguation: it is a different class from the classic engine's `SendSideBandwidthEstimation.java` record (linked in `links:`; 2018 libwebrtc port used by `GoogleCc` bwe1, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:27,62). This record covers only the Kotlin bwe2 class.

## In the system

docs/02-media-plane.md#5 item 3 names `SendSideBandwidthEstimation` as part of `GoogleCc2`; docs/07-rust-port-architecture.md#3.3 assigns it to `bridge::bwe`. `GoogCcNetworkController` owns the single instance (GoogCcNetworkController.kt:707) and drives it: periodic `updateEstimate` (126), REMB `updateReceiverEstimate` (152), RTT `updateRtt` and `updatePropagationRtt` (167, 179, 332), sent packets `onSentPacket` (181), bitrate constraints `setBitrates`/`setMinMaxBitrate` (262, 217), receiver-report loss `updatePacketsLost` (281, 360), acknowledged rate (379), delay-based estimate (420), and the loss-based update from transport feedback (422). Its outputs feed the target-rate computation: `targetRate` (481), `lossBasedState` (482), `isRttAboveLimit` (538), `getEstimatedLinkCapacity` for the stable rate (471, 497). The final estimate reaches the allocator with the 15 percent threshold semantics (R-mx-004, docs/02-media-plane.md:167).

## Behavior notes

1. `RttBasedBackoff` (93-117): constants fixed — 3 s RTT limit, drop 20 percent per 1 s interval, 5 kbps floor. `correctedRtt` extends the last propagation RTT by the idle time since the last RTT update, so paused sending cannot trip the backoff (112-116).
2. RTT backoff in `updateEstimate`: while RTT is above the limit, the target drops by `dropFraction = 0.8` at most once per 1 s, floored at 5 kbps, and reports the backoff to link capacity; otherwise limits are just re-applied (238-251).
3. Start phase: for the first `kStartPhase = 2 s` after the first receiver report (or before any), with zero fraction loss and while the loss-based estimator is not ready for start phase, the target rises to the max of the receiver limit and the delay-based limit (253-274, 470-471).
4. When `lossBasedBandwidthEstimatorV2.isReady()`, its result wins outright: state copied, target set from its bandwidth estimate (282-287; LossBasedBweV2.kt:149-172 defines the fallback shape).
5. Legacy loss path (loss-based v2 not ready), only while the last loss report is fresher than `1.2 x kMaxRtcpFeedbackInterval` (6 s): loss <= 2 percent (or target below the bitrate threshold, default zero) increases to `1.08 x` the minimum target of the last `kBweIncreaseInterval = 1 s` plus 1 kbps; loss in 2-10 percent does nothing; loss > 10 percent multiplies the target by `(512 - fractionLossQ8)/512`, at most once per `kBweDecreaseInterval = 300 ms` + RTT per loss report (289-335, 119-123, 131-133).
6. The 1 s minimum history (`updateMinHistory`) is a monotone deque: entries older than 1 s are dropped, and entries with a target >= the current target are popped before push (501-520).
7. `targetRate()` = `max(minBitrateConfigured, min(currentTarget, receiverLimit))` unless `disableReceiverLimitCapsOnly` (constant false) (216-222, 581-583).
8. Limits: `updateReceiverEstimate` maps a zero REMB to infinity; `updateDelayBasedEstimate` maps a zero delay-based estimate to infinity (351-373). `getUpperLimit()` = `min(delayBasedLimit, maxBitrateConfigured)` (and receiver limit under the constant flag) (524-530). `updateTargetBitrate` clamps to the upper limit, warns when below min, and feeds link capacity (562-570).
9. Configured bitrates: min is floored at `kCongestionControllerMinBitrate` (5000 bps, BweDefines.kt:31); a non-positive or infinite max becomes `kDefaultMaxBitrate` (1 Gbps); both are forwarded to the loss-based estimator (436-444, 124).
10. `setSendBitrate` clears the delay-based limit before applying, so an explicit set is not capped by a stale estimate (428-434).
11. Loss accounting in `updatePacketsLost`: reports accumulate until the expected packet count reaches `kLimitNumPackets = 20`; fraction loss is Q8 (`lost << 8 / expected`) capped at 255; accumulators reset and `updateEstimate` runs immediately (376-404).
12. RTT updates only overwrite when greater than zero (FlexFEC endpoints send no SRs) (407-418).
13. `onRouteChange` resets all filters and targets, and replaces the loss-based v2 estimator with a fresh one when `useInStartPhase` is set (189-214; LossBasedBweV2.kt:485).
14. `LinkCapacityTracker` (49-91): tracks capacity in bps as an EWMA with `alpha = exp(-delta/10 s)` applied only on increases, hard-capped down on delay-estimate decreases and RTT backoff, and seeded by the starting rate (54-90).
15. UMA ramp-up bookkeeping (473-496, 586-595) is scaffolding with TODO histogram stubs; it records state but emits nothing.

## Rust design

`struct SendSideBandwidthEstimation` in `bridge::bwe`, pure and synchronous, plus `struct LinkCapacityTracker` and `struct RttBasedBackoff` (or inline modules). No async and no locks; the controller calls it from the endpoint task. `minBitrateHistory` ports as a `VecDeque<(Instant, Bandwidth)>` with the monotone-deque discipline of fact 6. `LossBasedBweV2` is a by-value field, replaced on `on_route_change` exactly as fact 13. Sentinel arithmetic on `Instant.MIN/MAX` and `Bandwidth.INFINITY` needs the same helpers as the other bwe2 ports; keep the zero-to-infinity mappings of fact 8, they are observable. Drop fact 15's UMA scaffolding (dead weight, no output); record the drop here as the one deliberate deviation. Time-series logging maps to lazy `tracing` events (`RtcEventBweUpdateLossBased` fields, 543-558).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs per control event — periodic tick (~1 s scale), each feedback report, each REMB/RTCP report; never per packet. Allocations upstream: deque nodes in the min history and the time-series point when enabled. Copies: values only. Locks/syscalls: none. At 10x scale: state is fixed size. Mostly "none applies"; S1-style hygiene only.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop UMA ramp-up scaffolding (fact 15) | Smaller state and code; no behavior change | low | Upstream fields write nothing (TODO histograms, SendSideBandwidthEstimation.kt:473-496, 586-595); carrying dead state invites divergence |
| Reuse min-history deque capacity; avoid pair allocation per update | Removes per-tick allocation on the periodic path | low | The deque holds at most ~1 entry per update within 1 s (501-520); reserved capacity covers it (docs/10#5 item 1) |

## Tests and fixtures

Port `SendSideBandwidthEstimationTest.kt`. It is pure logic over injected timestamps and synthetic reports; no wire fixture is required for acceptance (`fixtures_needed` empty). Tests must pin facts 2, 3, 5, 8, 11, and 14 — these set the target rate that clients experience.

## Open questions

- Whether `updatePacketsLost` is ever driven in the Jitsi wiring with real receiver reports (SR/RR) in addition to transport feedback; the controller calls it at GoogCcNetworkController.kt:281 and 360-363, but the bwe2 path usually relies on the loss-based v2 estimator (fact 4). Resolve when the `GoogCcNetworkController` record is written.
- The `UmaState` transitions and `rampupUmaStatsUpdated` bookkeeping (158-179) may be read by tests; confirm before deleting in the port. Resolve by porting the upstream test first.
