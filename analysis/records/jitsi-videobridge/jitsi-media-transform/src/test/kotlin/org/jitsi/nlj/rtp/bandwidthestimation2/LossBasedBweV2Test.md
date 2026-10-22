---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2Test.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2Test.kt
lang: kt
loc: 1609
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---

## Purpose

Unit tests of `LossBasedBweV2`, the largest test in the bwe2 directory (60+ scenarios). Port of WebRTC `loss_based_bwe_v2_test.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2Test.kt:35-39). It pins config validation, the candidate search, the loss-driven state machine, and ALR/padding behavior.

## In the system

Acceptance check named in the LossBasedBweV2.md record's `tests_to_port`. A shared `config(enabled, valid)` builder fixes every tuning constant (LossBasedBweV2Test.kt:55-84), and three packet builders produce observations: 2 received, 10 percent loss, 50/100 percent loss (LossBasedBweV2Test.kt:99-146).

## Behavior notes

1. Config validity: zero `bandwidthRampupUpperBoundFactor`, non-positive candidate factors, or candidates that cannot straddle the estimate disable the estimator or make it return the delay-based estimate unchanged (LossBasedBweV2Test.kt:149-203).
2. Estimate production: no initialization or too-few observations means not-ready with `Bandwidth.INFINITY`; valid 2-packet observations with a 600 kbps seed produce a finite estimate (LossBasedBweV2Test.kt:205-260).
3. Caps and floors: 100 percent loss caps at exactly 100 kbps (TCP fairness), the estimate never exceeds the delay-based estimate when the network is normal, and back-off lands on 0.85*acked unless in ALR (LossBasedBweV2Test.kt:338-420, 918-982).
4. Candidate selection and state: 10 percent loss below a 20 percent threshold selects the high candidate, above a 5 percent threshold the low one; state moves DelayBased -> Increase -> Decrease/Hold per bounds and the 300 ms delayed-increase window (LossBasedBweV2Test.kt:855-917, 559-643, 743-824).

## Rust design

Port as `crates/bridge::bwe::loss_based_bwe_v2::tests`. Port the `config()` builder verbatim — its 20 fields are the tuning contract (docs/02 R-mx-004 threshold semantics). The packet builders become fixture functions over a mutable transport-sequence counter. Split into several `#[cfg(test)]` modules by scenario family if the file grows past rustfmt limits.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::loss_based_bwe_v2::tests`. Vectors to keep: `kObservationDurationLowerBound = 250 ms`, `kDelayedIncreaseWindow = 300 ms`, `kMaxIncreaseFactor = 1.5`, `kPacketSize = 15000` bytes (LossBasedBweV2Test.kt:51-54); candidate factors [1.1, 1.0, 0.95], `newtonIterations = 2`, `newtonStepSize = 0.4`, `observationWindowSize = 15`, `temporalWeightFactor = 0.98` (LossBasedBweV2Test.kt:55-84); thresholds 0.20/0.05 (LossBasedBweV2Test.kt:855-917); the 100 kbps TCP-fair cap. No wire fixtures.

## Open questions

Field-trial-gated scenarios (`EstimateIncreaseSlowlyFromInstantUpperBoundInAlrIfFieldTrial`, padding ones) depend on config flags upstream does expose; port them against the same `Config` fields. Resolve by diffing `LossBasedBweV2.Config` against the test's `config()` builder during the port.
