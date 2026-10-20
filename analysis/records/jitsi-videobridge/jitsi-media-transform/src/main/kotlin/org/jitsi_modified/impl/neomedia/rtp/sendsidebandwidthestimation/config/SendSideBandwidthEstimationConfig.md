---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt
lang: kt
loc: 124
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [REMB]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
---

## Purpose

Eight jitsi-metaconfig properties for the classic loss-based send-side bandwidth estimator: default low-loss, high-loss, and bitrate thresholds, plus a parallel set of "experiment" thresholds that activate per instance with a configurable probability (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt:25-124).

## In the system

Read once in the `SendSideBandwidthEstimation` constructor: it draws against `lossExperimentProbability` and `timeoutExperimentProbability` and installs either the default or the experimental threshold set (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java:216-241). `reset()` at line 246 does not re-read config. That class is the loss-based half of the classic `GoogleCcEstimator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:26-27, 62), used on the receive-side REMB path and the classic send-side engine. Bitrate values parse through [[jitsi-videobridge:.../util/Bandwidth.kt]].fromString (SendSideBandwidthEstimationConfig.kt:47-50).

## Behavior notes

1. `defaultLowLossThreshold` Double, key `jmt.bwe.send-side.low-loss-threshold`, default 0.02 (SendSideBandwidthEstimationConfig.kt:27-28, 35; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:26).
2. `defaultHighLossThreshold` Double, key `jmt.bwe.send-side.high-loss-threshold`, default 0.1 (SendSideBandwidthEstimationConfig.kt:37-38, 45; reference.conf:27).
3. `defaultBitrateThreshold` Bandwidth parsed from a string, key `jmt.bwe.send-side.bitrate-threshold`, default "100 kbps" (SendSideBandwidthEstimationConfig.kt:47-50, 56-59; reference.conf:28).
4. Every experiment property reads the legacy key under `org.jitsi.impl.neomedia.rtp.sendsidebandwidthestimation.SendSideBandwidthEstimation.*` first and the new `jmt.bwe.send-side.*` key second (SendSideBandwidthEstimationConfig.kt:61-67, 75-78, 87-90, 113-116).
5. `lossExperimentProbability` default 0 (SendSideBandwidthEstimationConfig.kt:64-67, 73; reference.conf:30-31).
6. `experimentalLowLossThreshold` and `experimentalHighLossThreshold` default to the same values as the default set via config indirection (SendSideBandwidthEstimationConfig.kt:75-78, 87-90; reference.conf:32-33).
7. `experimentalBitrateThreshold` converts the legacy integer `bitrateThresholdKbps` with `kbps` and parses the new key as a Bandwidth string (SendSideBandwidthEstimationConfig.kt:98-102, 108-111; reference.conf:34).
8. `timeoutExperimentProbability` default 0 (SendSideBandwidthEstimationConfig.kt:113-116, 122; reference.conf:37-38).
9. All properties are `by config` delegates resolved lazily on first read (SendSideBandwidthEstimationConfig.kt:27-116).

## Rust design

A `SendSideBweConfig` struct loaded once at startup: `low_loss: f64`, `high_loss: f64`, `bitrate_threshold: Bandwidth`, plus the experiment block `{ probability: f64, low_loss, high_loss, bitrate_threshold }` and `timeout_experiment_probability`. Accept both the legacy and new key names for the experiment block (fact 4), logging a deprecation warning on the legacy names, so operator configs keep working. With both probabilities at their default 0 (facts 5, 8) the estimator always installs the default set, which is the behavior a default Rust deployment must match. The per-instance probability draw happens in the estimator port, not here.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) zero: startup-only configuration. (5) nothing at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | startup-only configuration (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file; the estimator's suites (`SendSideBandwidthEstimation` tests) run against defaults. Add a Rust test at port time asserting defaults (facts 1-3, 5, 8) and that a legacy experiment key parses (fact 4).

## Open questions

- jitsi-metaconfig precedence when both the legacy and the new key are set for one property (fact 4). Resolve from jitsi-metaconfig semantics or a config experiment; the Rust port must pick the same winner. Same open question as the BandwidthEstimatorConfig record.
