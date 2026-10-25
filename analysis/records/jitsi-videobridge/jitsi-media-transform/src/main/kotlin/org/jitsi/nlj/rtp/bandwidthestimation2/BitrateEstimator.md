---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt
lang: kt
loc: 154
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
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---
## Purpose

Windowed Bayesian throughput estimator over acknowledged bytes: it accumulates bytes in a sliding window, forms a kbps sample each time the window completes, and blends samples into an estimate weighted by sample uncertainty. Port of WebRTC `bitrate_estimator.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt:33-42).

## In the system

The only production consumer is `AcknowledgedBitrateEstimator`, which owns one instance and calls `update` per acknowledged packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt:27-33, 42-43). That wrapper is the non-default branch of the factory, so this estimator is inactive under default configuration (see the interface record). The class is `open` only so tests can spy it (AcknowledgedBitrateEstimatorTest.kt:36-38).

## Behavior notes

1. Field-trial knobs are hard-wired: `uncertaintyScale = 10`, `uncertaintyScaleInAlr = 10`, `smallSampleUncertaintyScale = 10`, `smallSampleThreshold = 0`, `uncertaintySymmetryCap = 0`, `estimateFloor = 0` (BitrateEstimator.kt:43-52). With the cap and threshold zero, the "small sample" and ALR scale branches all resolve to the same factor 10, and the Bayesian denominator degenerates to the current estimate (BitrateEstimator.kt:84-89).
2. Window selection: 500 ms initial window until the first estimate exists, then a 150 ms window (BitrateEstimator.kt:59-60, 148-151).
3. The first completed sample initializes the estimate directly, without blending (BitrateEstimator.kt:66-70).
4. Window mechanics in `updateWindow`: time moving backwards resets state; a silence gap longer than the window zeroes the accumulator and folds `currentWindowMs` modulo the window; the window closes when `currentWindowMs >= rateWindowMs`, producing `sample = 8 * sum / windowMs` kbps and resetting the accumulator (BitrateEstimator.kt:107-136).
5. Bayesian update: predicted variance is `var + 5`; the estimate is the uncertainty-weighted mean of the old estimate and the sample; variance is the harmonic combination; the estimate is floored at 0 (BitrateEstimator.kt:91-104).
6. `bitrate()` returns null until the first sample; `peekRate()` returns the in-window rate `sum / currentWindowMs` when the partial window is non-empty (BitrateEstimator.kt:138-140).
7. `expectFastRateChange` bumps variance by 200 so the next samples can move the estimate quickly (BitrateEstimator.kt:142-146).
8. Numeric types: estimate and variance are `Float` (f32); sums are bytes as Int (BitrateEstimator.kt:44, 56-57).

## Rust design

`struct BitrateEstimator` with the same fields; keep `f32` for `bitrate_estimate_kbps` and `bitrate_estimate_var` so rounding matches the Kotlin float path bit-for-bit on the same operation order. The three `update`/`bitrate`/`expect_fast_rate_change` members become inherent methods; no trait is needed because the wrapper is the only owner. `peekRate` returns `Option<Bandwidth>`. The class is synchronous and allocation-free per call (fact 4 arithmetic only), so it stays on the endpoint's BWE task without locks.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs once per acknowledged packet in feedback vectors. Allocations per call: zero. Copies: none. Locks: none. Syscalls: none. At 10x scale, arithmetic only; nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep f32 state and operation order exactly as upstream (no f32→f64 "improvement") | Zero-cost parity: estimate sequences match upstream bit-for-bit, making golden tests exact | none | Checklist item 6: correctness before speed; divergent rounding would shift backoff timing relative to stock clients (docs/10 section 1) |

## Tests and fixtures

No dedicated upstream test exists for `BitrateEstimator` alone. Its observable contract is pinned through `AcknowledgedBitrateEstimatorTest.kt` (spy-based delegation checks, AcknowledgedBitrateEstimatorTest.kt:36-125). For the Rust port, add direct unit tests for facts 2-7 (window rollover, backwards time, first-sample init, variance bump) because the spy tests do not cover the math. No fixtures.

## Open questions

1. The upstream WebRTC test for this estimator was not ported by Jitsi. Whether a reference trace (sample in, estimate out) should be generated from the Kotlin implementation as a golden fixture. resolved: yes — generate the sample-in/estimate-out trace from the Kotlin implementation during the `bridge::bwe` port; with no upstream test to port, the trace is the only golden source for `BitrateEstimator`'s windowed-rate math.
