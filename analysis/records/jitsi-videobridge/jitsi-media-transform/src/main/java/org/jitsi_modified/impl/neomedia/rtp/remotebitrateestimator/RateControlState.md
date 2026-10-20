---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlState.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlState.java
lang: java
loc: 28
kind: source
priority: 0
target: bridge
subsystem: media.estimation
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
---

## Purpose

A package-private enum with three constants: `kRcHold`, `kRcIncrease`, `kRcDecrease`. It names the state of the AIMD rate controller used by the classic (REMB-era) receive-side bandwidth estimator. The header comment says it mirrors `webrtc/modules/remote_bitrate_estimator/include/bwe_defines.h` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlState.java:18-28).

## In the system

The only user is `AimdRateControl` in the same package, which is analyzed by its own record. It stores the state in a field (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java:78) and drives all transitions (AimdRateControl.java:223, 265-278, 285, 387). `AimdRateControl` is owned by `RemoteBitrateEstimatorAbsSendTime`, the delay-based half of the classic `GoogleCc` engine ([jitsi-videobridge:.../RemoteBitrateEstimatorAbsSendTime.java] record). docs/02-media-plane.md#5 lists this stack as the `GoogleCc` engine choice (docs/02-media-plane.md:163-165).

A second, independent copy of this enum exists as a nested type in the GoogCC2 port; do not confuse the two (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt:351).

## Behavior notes

1. The enum declares exactly `kRcHold`, `kRcIncrease`, `kRcDecrease`, in that order, with no fields or methods (RateControlState.java:23-28).
2. All uses are inside `AimdRateControl`; no other file in the tree references this type. Verified by grep over `reference/jitsi-videobridge`.

## Rust design

Port as `enum RateControlState { Hold, Increase, Decrease }` inside the `aimd` module of the classic estimator. Keep it private to that module. This mirrors how the GoogCC2 port already nests its own copy (bandwidthestimation2/AimdRateControl.kt:351), so two small enums are upstream-faithful; a shared enum would couple the two engines without behavioral benefit.

## Performance opportunities

None applies. The type is a three-variant enum with no data path, no allocation, no locks, no syscalls. docs/10-performance-playbook.md#5 items 1-4 do not touch it.

## Tests and fixtures

No upstream test targets this enum directly. It is exercised end to end by `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt` through `GoogleCcEstimator` (BandwidthEstimationTest.kt:218, 230-243), which is listed in the `AimdRateControl` and `RemoteBitrateEstimatorAbsSendTime` records. That test is the acceptance gate for this enum; port it with those records. No fixtures needed.

## Open questions

none
