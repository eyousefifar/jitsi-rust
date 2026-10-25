---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt
lang: kt
loc: 101
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetectorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudget.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
---
## Purpose

Application-limited-region (ALR) detector: from bytes sent and elapsed time it tracks a send budget against 80% of the estimated bandwidth, and reports when the sender is application-limited (not able to fill the link). The signal gates probing and rate adaptation inside GoogCC2. Port of WebRTC `alr_detector.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt:18-25).

## In the system

`GoogCcNetworkController` owns the only instance (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt:708). It feeds `onBytesSent` per sent packet (GoogCcNetworkController.kt:172), feeds `setEstimatedBitrate` whenever the loss-based target changes (GoogCcNetworkController.kt:514), and reads `getApplicationLimitedRegionStartTime` on process ticks, feedback, and sent packets (GoogCcNetworkController.kt:127, 173, 369). The start time flows into `ProbeController.setAlrStartTimeMs` (GoogCcNetworkController.kt:128, 436) and into the ALR flag for the acknowledged estimator and `DelayBasedBwe` (GoogCcNetworkController.kt:173, 407-412). The class is documented not thread-safe (AlrDetector.kt:44); the controller serializes it.

## Behavior notes

1. The `AlrDetectorConfig` defaults (0.65 usage, 0.80 start, 0.50 stop) are NOT the operating configuration: the detector uses `kDefaultProbingScreenshareBweSettings` = usage 0.80, start budget level 0.40, stop budget level -0.60 (AlrDetector.kt:27-36, 86, 93-100).
2. `onBytesSent` records only the timestamp on the first call and returns without touching the budget (AlrDetector.kt:47-53).
3. Each subsequent call: `useBudget(bytes)` then `increaseBudget(deltaMs)` on an `IntervalBudget(0, canBuildUpUnderuse = true)` (AlrDetector.kt:54-58, 90; IntervalBudget.kt:29-32).
4. ALR starts when `budgetRatio() > startBudgetLevelRatio (0.40)` while not started; ALR ends when `budgetRatio() < startBudgetLevelRatio (0.40)` while started (AlrDetector.kt:59-70). The exit comparison reuses the start threshold; `stopBudgetLevelRatio` (-0.60) is declared but never read (AlrDetector.kt:35, 60-70). Port the code as written, not the WebRTC two-threshold design.
5. `alrStartedTimeMs` is stamped with `System.currentTimeMillis()`, wall clock, not the media send-time timeline (AlrDetector.kt:63). Consumers treat it as a millisecond timestamp (GoogCcNetworkController.kt:127, 372-374).
6. `setEstimatedBitrate` sets the budget target to `bitrate * 0.80 / 1000` kbps, truncated to Int (AlrDetector.kt:77-80).
7. The state-change branch contains an empty TODO for event logging (AlrDetector.kt:71-73).

## Rust design

`struct AlrDetector { last_send_time_ms: Option<i64>, budget: IntervalBudget, alr_started_time_ms: Option<i64> }` with the screenshare constants inlined as the defaults of an `AlrDetectorConfig`. Millisecond timestamps stay `i64` epoch-millis to match the wall-clock contract of fact 5; do not switch to `Instant` alone, because `ProbeController` consumes the raw ms value. Keep `stop_budget_level_ratio` in the config type (documented unused) or drop it with a comment; keep the single-threshold state machine of fact 4 exactly. No allocation per packet: the struct is four scalars.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): `onBytesSent` runs once per sent media packet, so it sits on the send path. Allocations: zero. Copies: none. Locks: none (single-owner). Syscalls: none; note `System.currentTimeMillis()` in the ALR-start path only (fact 5), not per packet. At 10x scale, integer arithmetic per packet; nothing breaks. No docs/10 section 2-4 technique applies beyond keeping the zero-allocation shape.

None applies: per-packet work is two integer budget updates and one comparison (AlrDetector.kt:54-70; IntervalBudget.kt:48-61).

## Tests and fixtures

Port `AlrDetectorTest.kt`: ALR starts below 20% usage and ends above it (lines 83-109), a short 150% spike does not exit ALR (111-136), and a bandwidth-estimate drop keeps ALR until traffic resumes at the new target (138-162). The helper `SimulateOutgoingTrafficIn` (lines 37-79) must be ported with the tests. These tests pin the effective 0.80/0.40 constants of fact 1. `IntervalBudgetTest.kt` covers the budget primitive separately (see the IntervalBudget record). No fixtures.

## Open questions

1. The unused `stopBudgetLevelRatio` and the `AlrDetectorConfig` defaults that never apply make the config surface misleading. Whether WebRTC upstream at the same revision uses the stop threshold in the exit branch; the port currently follows this file. blocked: needs a diff against `alr_detector.cc` in the pinned WebRTC tag (branch-heads/7204) — no libwebrtc checkout under `reference/` (reference/webrtc is webrtc-rs).
