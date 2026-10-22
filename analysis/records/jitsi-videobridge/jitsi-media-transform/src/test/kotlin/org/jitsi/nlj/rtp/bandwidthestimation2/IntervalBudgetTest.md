---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudgetTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudgetTest.kt
lang: kt
loc: 119
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudget.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
---

## Purpose

Unit tests of `IntervalBudget`, the pacing byte budget. Port of WebRTC `interval_budget_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudgetTest.kt:30-33). Nine tests pin the budget window clamps.

## In the system

Acceptance check named in the IntervalBudget.kt record's `tests_to_port`. The budget backs `BitrateProber` and pacer accounting; the test uses only `increaseBudget`, `useBudget`, `setTargetRateKbps`, `budgetRatio`, and `bytesRemaining` (IntervalBudgetTest.kt:35-119).

## Behavior notes

1. A fresh budget at 100 kbps reports ratio 0.0 and 0 bytes remaining (IntervalBudgetTest.kt:37-41).
2. `increaseBudget(50 ms)` yields ratio `kWindowMs / (100 * deltaTimeMs)` and `timeToBytes(100, 50)`; 1000 ms clamps to ratio 1.0 and window-capped bytes (IntervalBudgetTest.kt:43-57).
3. Changing the target rate rebalances: after filling to the window at 100 kbps then halving to 10 kbps, ratio stays 1.0 with bytes recomputed at the new rate; doubling the rate leaves ratio 0.5 (IntervalBudgetTest.kt:59-75).
4. Overuse mirrors underuse with a negative ratio clamped at -1.0; the `canBuildUpUnderuse` flag decides whether repeated underuse accumulates past one window (IntervalBudgetTest.kt:77-117).

## Rust design

Port as `crates/bridge::bwe::interval_budget::tests`. Keep `timeToBytes(kbps, ms) = kbps * ms / 8` as a test-local helper; assert ratios as exact `f64` expressions from the source, not rounded literals.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::interval_budget::tests`. Vectors to keep: `kWindowMs = 500`, `kBitrateKbps = 100`, delta/overuse times 50 and 1000 ms, the ratio formulas `±kWindowMs / (100 * dt)`, and the build-up flag pair (true/false). No fixtures.

## Open questions

none
