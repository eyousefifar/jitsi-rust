---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt
lang: kt
loc: 31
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
---

## Purpose

Two jitsi-metaconfig properties that parameterize the classic REMB-path overuse detector: the initial overuse threshold and the minimum time in an overusing state before it counts (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt:21-31).

## In the system

Read by the Java classes of the classic estimator chain: `OveruseDetector` captures `overusingTimeThreshold` into a static final field (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java:50), and `OverUseDetectorOptions` defaults its `initialThreshold` field from this config (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java:41). That chain runs inside `RemoteBitrateEstimatorAbsSendTime`, the delay-based half of `GoogleCcEstimator`, which serves the receive-side REMB path and the classic send-side engine (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:26, 54). The classic engine is only constructed when the estimator selection names `GoogleCc` (see the BandwidthEstimatorConfig record); the default is `GoogleCc2`.

## Behavior notes

1. `initialThreshold` is a Double read from `jmt.bwe.overuse-detector.initial-threshold`; shipped default 25.0 (OveruseDetectorConfig.kt:23-25; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:43).
2. `overusingTimeThreshold` is a Double read from `jmt.bwe.overuse-detector.overusing-time-threshold`; shipped default 100.0 (OveruseDetectorConfig.kt:27-29; reference.conf:44).
3. Both properties resolve lazily on first read through `by config` delegates; a missing key after defaults would fail at that first read (OveruseDetectorConfig.kt:23-29).

## Rust design

Two `f64` fields on the classic-estimator config struct, loaded once at startup from the same keys with the same defaults (facts 1-2). The GoogCC2 estimator keeps its own constants (TrendlineEstimator uses a hard-coded threshold; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt:58), so these keys affect only the classic path. No hot-path reads.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) zero: startup-only configuration. (5) nothing at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | startup-only configuration (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file; the classic estimator tests (`RemoteBitrateEstimatorAbsSendTime` suites) run against default values. Add a Rust test at port time asserting the two keys parse and default to 25.0 and 100.0.

## Open questions

- The units of the two thresholds (threshold in ms^2-ish drift units, time threshold in ms) are defined by the consumers' records. unverified here; see the OveruseDetector and OveruseEstimator records.
