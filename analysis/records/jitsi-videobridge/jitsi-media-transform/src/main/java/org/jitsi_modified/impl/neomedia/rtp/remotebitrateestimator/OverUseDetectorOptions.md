---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java
lang: java
loc: 44
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt]]"
---
## Purpose

Value bundle of the tunable initial values for the over-use estimator and detector: initial slope, offset, noise, process-noise pair, state-covariance matrix, and detector threshold. Lineage: `webrtc/common_types.h` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java:20-28).

## In the system

`RemoteBitrateEstimatorAbsSendTime.Detector` constructs one default instance and hands it to both `OveruseEstimator` and `OveruseDetector` (RemoteBitrateEstimatorAbsSendTime.java:258-261, 426-435). Those two records consume the fields; this file owns no behavior.

## Behavior notes

1. Initial slope is `8.0 / 512.0`; initial offset and average noise are 0; initial noise variance is 50 (OverUseDetectorOptions.java:30, 35, 39, 43).
2. Initial process noise is the pair `{1e-10, 1e-2}` (OverUseDetectorOptions.java:37).
3. Initial state covariance `initialE` is the fixed matrix `{{100, 0}, {0, 1e-1}}` (OverUseDetectorOptions.java:32-33). It is declared `final`; the estimator deep-copies it at construction (OveruseEstimator.java:135).
4. `initialThreshold` is read once from the config key `jmt.bwe.overuse-detector.initial-threshold` (OverUseDetectorOptions.java:41; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt:21-23). The other fields are hard constants, not configurable.
5. All fields are public and mutable; the tree never mutates them after construction (unverified absence, grep of main sources).

## Rust design

A `#[derive(Copy, Clone)] struct OverUseDetectorOptions` with `f64` fields and a `Default` impl holding the constants of facts 1-3. The `initial_e` matrix becomes `[[f64; 2]; 2]`. Read `initial_threshold` from the same config key through the bridge configuration layer at construction time. Because the struct is `Copy`, the deep copy of fact 3 disappears; the estimator copies the matrix into its state by value. Faithful port; no behavior change.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): constructed once per stream detector (RemoteBitrateEstimatorAbsSendTime.java:258-261). No per-packet work exists here. Zero allocations, copies, locks, syscalls on any hot path. Techniques: none applies.

## Tests and fixtures

No upstream test covers this file (unverified absence, grep of the test tree). It is exercised through the estimator and detector tests named in the linked records. A single Rust unit test should assert the `Default` constants of facts 1-3 so drift is caught. No fixture needed.

## Open questions

1. The shipped default of `jmt.bwe.overuse-detector.initial-threshold` lives in the config layer outside this repo path. Resolve when porting bridge configuration. Unverified. resolved: reference.conf:42-45 (jitsi-media-transform/src/main/resources) ships overuse-detector.initial-threshold = 25.0
