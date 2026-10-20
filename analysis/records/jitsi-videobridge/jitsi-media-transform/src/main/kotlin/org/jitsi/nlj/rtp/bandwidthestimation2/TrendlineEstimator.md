---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt
lang: kt
loc: 311
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt]]"
---

## Purpose

The trendline delay-increase detector of `GoogleCc2`: it accumulates one-way delay gradients, smooths them, fits a least-squares slope over a 20-packet window, and classifies the path as overusing, underusing, or normal bandwidth (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt:27-36). It is a Kotlin port of libwebrtc `trendline_estimator` (Chromium 138, branch-heads/7204). This is the "delay-based estimator" core named by R-mx-003.

## In the system

`DelayBasedBwe` constructs it as its `delayDetector` (DelayBasedBwe.kt:46), typed as `DelayIncreaseDetectorInterface`; `InterArrivalDelta` computes the send/receive deltas it consumes. `GoogCcNetworkController` downcasts `delayDetector` to `TrendlineEstimator` for diagnostics (`trend()`, GoogCcNetworkController.kt:663), so the concrete type is part of the wiring. Its `state()` (`BandwidthUsage`) drives the AIMD rate control in `DelayBasedBwe`. Docs/02-media-plane.md#5 item 3 names `TrendlineEstimator`; docs/07-rust-port-architecture.md#3.3 puts the trendline core in the port list (`bridge::bwe`).

## Behavior notes

1. `update` only acts when the caller calculated deltas; `state()` returns the stored hypothesis (TrendlineEstimator.kt:133-155).
2. Filtering: `accumulatedDelay += (recvDelta - sendDelta)`, then `smoothedDelay = 0.9 * smoothedDelay + 0.1 * accumulatedDelay` (`kDefaultTrendlineSmoothingCoeff`) (TrendlineEstimator.kt:84-93, 225).
3. Window: `PacketTiming(arrival - firstArrival, smoothed, accumulated)` entries in a deque capped at `windowSize = 20`; the arrival-time base keeps values small (TrendlineEstimator.kt:47-48, 95-104, 254).
4. Slope: least-squares linear fit over the full window (center-of-mass form); a zero denominator keeps the previous trend (TrendlineEstimator.kt:106-123, 264-288).
5. `enableSort` and `enableCap` are constant false, so sorting is skipped and the slope cap (`computeSlopeCap`) is dead code carried from libwebrtc field trials (TrendlineEstimator.kt:99-101, 115-122, 238-245, 290-311).
6. `detect`: `modifiedTrend = min(numOfDeltas, 60) * trend * 4.0` (`kMinNumDeltas`, `kDefaultTrendlineThresholdGain`); `numOfDeltas` counts updates capped at 1000 (TrendlineEstimator.kt:157-163, 84-86, 226-231).
7. Overuse: while `modifiedTrend > threshold`, an overuse timer accumulates `tsDelta` (initialized to half the first interval); overuse fires only when the timer exceeds `kOverusingTimeThreshold = 10.0 ms`, more than one sample overused, and `trend >= prevTrend` (TrendlineEstimator.kt:169-186, 229).
8. Underuse when `modifiedTrend < -threshold`; otherwise normal. Both reset the overuse state (TrendlineEstimator.kt:187-195).
9. Fewer than two deltas always classify normal (TrendlineEstimator.kt:158-161).
10. Adaptive threshold: `threshold += k * (|modifiedTrend| - threshold) * timeDelta`, with `kUp = 0.0087` and `kDown = 0.039`, `timeDelta` clamped to 100 ms, spikes beyond `threshold + 15 ms` (`kMaxAdaptOffsetMs`) skipped, threshold clamped to [6.0, 600.0], initial value 12.5 (TrendlineEstimator.kt:59-60, 200-222, 228).
11. Exposed read-only fields `threshold`, `prevModifiedTrend`, `prevTrend` exist for tests and diagnostics (GoogCcNetworkController.kt:663) (TrendlineEstimator.kt:59-67).

## Rust design

`struct TrendlineEstimator` in `bridge::bwe` implementing the `DelayIncreaseDetector` trait (the port of DelayIncreaseDetectorInterface.kt). Plain synchronous math; no async, no locks. The window is a fixed `[PacketTiming; 20]` ring with a count — upstream's `ArrayDeque` never exceeds `windowSize` (TrendlineEstimator.kt:102-104). Keep `f64` for all filter state and copy the constants of facts 2, 6, 10 as named `const`s. Drop the dead `TrendlineEstimatorSettings` class (fact 5) but keep the two boolean behaviors as constants set false, documented against upstream lines; this is safe because no config path writes them. Time-series logging maps to lazy `tracing` (`trendline_updated`, `trendline_detect`, TrendlineEstimator.kt:124-128, 164-168). The `check(packets.size >= 2)` in `linearFitSlope` becomes `debug_assert!` (TrendlineEstimator.kt:265).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs once per delay delta (per packet pair, sub-packet-rate). Allocations upstream: one `PacketTiming` deque node per update. Copies: none. Locks/syscalls: none. At 10x scale: fixed 20-entry window; nothing grows. Nearly "none applies".

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed 20-slot ring instead of `ArrayDeque` | Zero allocation per delta on the estimator path | low | Window size is a compile-time constant (TrendlineEstimator.kt:102-104, 254); heap per sample is waste (docs/10#2 S1) |

## Tests and fixtures

Port `TrendlineEstimatorTest.kt`. It is pure logic over synthetic delta sequences; no wire fixture is needed for acceptance (`fixtures_needed` empty). Tests must pin facts 7 and 10 exactly — the threshold adaptation schedule is what distinguishes GCC from a fixed-threshold detector and is client-visible through rate behavior.

## Open questions

- Whether any Jitsi config flips the dead `enableCap`/`enableSort` settings; the settings class has no setter (TrendlineEstimator.kt:238-256), so it is assumed fixed false. Resolve by re-grepping when a bwe2 config record exists.
