---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java
lang: java
loc: 35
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
---

## Purpose

Enum of the delay-gradient classification: normal, under-using, over-using. It carries a stable integer code for each value. Lineage: `webrtc/modules/remote_bitrate_estimator/include/bwe_defines.h` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java:18-23).

## In the system

`OveruseDetector.detect` produces it (OveruseDetector.java:86-159). `OveruseEstimator.update` consumes it to shape the Kalman process noise (OveruseEstimator.java:203-209, 220). `AimdRateControl.changeState` maps it onto the rate-control state machine (AimdRateControl.java:260-283). `RemoteBitrateEstimatorAbsSendTime` branches on it to trigger early estimate updates and exports it in `Statistics` for the stats path (RemoteBitrateEstimatorAbsSendTime.java:286-296, 384-395).

## Behavior notes

1. Values and wire codes: `kBwNormal` = 0, `kBwUnderusing` = -1, `kBwOverusing` = 1 (BandwidthUsage.java:23-30). `getValue()` returns the code (BandwidthUsage.java:32-34).
2. The integer code is only a stats label in this tree. It is written into the `utilization_hypothesis` and `delay_variation_estimation` time-series fields (OveruseDetector.java:144-154; OveruseEstimator.java:268-278). No protocol element on the wire carries it directly.

## Rust design

`enum BandwidthUsage { Normal = 0, Underusing = -1, Overusing = 1 }` with `#[derive(Copy, Clone, PartialEq, Eq)]` and a `code()` method. A fieldless enum with explicit discriminants reproduces the codes exactly. Keep it in the same Rust module as the detector. No behavior change is possible; this is a faithful port.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the type is a fieldless enum; zero allocations, zero copies, no locks, no syscalls, no cost at 10x. Techniques: none applies; there is no data path here.

## Tests and fixtures

No upstream test covers this file alone (unverified absence, grep of the test tree); it is exercised through the detector and estimator tests named in the linked records. No dedicated test or fixture is needed.

## Open questions

none
