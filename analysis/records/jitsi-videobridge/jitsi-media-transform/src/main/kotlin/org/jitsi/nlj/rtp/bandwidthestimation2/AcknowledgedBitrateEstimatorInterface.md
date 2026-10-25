---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt
lang: kt
loc: 82
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---
## Purpose

Defines the acknowledged-bitrate contract and the factory that picks the implementation, plus the `RobustThroughputEstimatorSettings` parameter block. It is a port of WebRTC `acknowledged_bitrate_estimator_interface.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt:24-29).

## In the system

`GoogCcNetworkController` is the only caller of `create()`: once at construction and once per network-route change reset (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt:88, 713). Both call sites pass no settings, so the default `enabled = true` selects `RobustThroughputEstimator` (AcknowledgedBitrateEstimatorInterface.kt:38-46, 53). The active configuration therefore never instantiates `AcknowledgedBitrateEstimator` in the current wiring.

## Behavior notes

1. The interface has five members: `incomingPacketFeedbackVector`, `bitrate`, `peekRate`, `setAlr`, `setAlrEndedTime` (AcknowledgedBitrateEstimatorInterface.kt:30-35).
2. `create(settings)` returns `RobustThroughputEstimator(settings)` when `settings.enabled`, else `AcknowledgedBitrateEstimator()` (AcknowledgedBitrateEstimatorInterface.kt:38-46).
3. `enabled` defaults to true (AcknowledgedBitrateEstimatorInterface.kt:53).
4. Window semantics: the robust estimator keeps the smallest window with at least `windowPackets` packets and at least `minWindowDuration` of time; it may exceed both bounds up to `maxWindowPackets` / `maxWindowDuration` (AcknowledgedBitrateEstimatorInterface.kt:55-66). Defaults: 20 packets, 500 packets max, 1 s min, 5 s max (AcknowledgedBitrateEstimatorInterface.kt:63-66).
5. An estimate requires at least `requiredPackets` = 10 packets in the window (AcknowledgedBitrateEstimatorInterface.kt:68-70).
6. `unackedWeight` defaults 1.0. The comment defines the contract: 0 when audio is excluded from allocation, 1 when audio is allocated but unacked (no transport-wide sequence numbers) (AcknowledgedBitrateEstimatorInterface.kt:72-81). The bridge always runs transport-cc on media it forwards, which makes the value moot in the default path.
7. `RobustThroughputEstimator` requires `enabled` to be true at construction (RobustThroughputEstimator.kt:38-44).

## Rust design

`trait AcknowledgedBitrateEstimator` with the five methods, and `RobustThroughputEstimatorSettings { enabled, window_packets, max_window_packets, min_window_duration, max_window_duration, required_packets, unacked_weight }`. The factory becomes `fn create(settings: &Settings) -> Box<dyn AcknowledgedBitrateEstimator>` (or an enum dispatch, which avoids vtable calls on the feedback path; both are correct). Durations use `std::time::Duration`. There is no upstream knob that reads these settings from config; they are compiled defaults in this tree, so the Rust port can hard-code them as constants with the same names.

## Performance opportunities

None applies. This file declares an interface and a data class; it runs no loop (AcknowledgedBitrateEstimatorInterface.kt:30-82). Checklist items 1-6 of docs/10-performance-playbook.md#5 have no surface here.

## Tests and fixtures

No dedicated test targets the interface. Port `RobustThroughputEstimatorTest.kt`, which exercises the default implementation selected by `create()` and pins the window semantics of facts 4-6. `AcknowledgedBitrateEstimatorTest.kt` covers the non-default branch (see the AcknowledgedBitrateEstimator record). No fixtures.

## Open questions

1. Whether the Rust port should keep the non-robust `AcknowledgedBitrateEstimator` branch at all, given no configuration path selects it in this tree. Resolve when the config surface of `bridge::bwe` is decided; keeping it is cheap and preserves parity. resolved: no config path selects the non-robust branch in this tree (grep); the port keeps the trait only if the robust/robust-with-limit switch needs it, else collapses to the robust estimator — decision recorded for the bwe module structure
