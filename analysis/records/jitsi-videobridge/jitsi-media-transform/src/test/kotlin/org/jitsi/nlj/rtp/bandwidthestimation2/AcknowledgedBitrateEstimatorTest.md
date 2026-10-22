---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorTest.kt
lang: kt
loc: 125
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt]]"
---

## Purpose

Unit tests of `AcknowledgedBitrateEstimator`. Port of WebRTC `acknowledged_bitrate_estimator_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorTest.kt:30-35). A MockK spy of `BitrateEstimator` pins delegation order.

## In the system

Acceptance check named in the [AcknowledgedBitrateEstimator.kt](../../../../../../../../main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.md) record's `tests_to_port`. The test injects the spy estimator through the constructor (AcknowledgedBitrateEstimatorTest.kt:37-41), so the Rust port needs the same seam: the wrapper takes a trait object.

## Behavior notes

1. `UpdateBandwidth`: one feedback vector of two packets produces exactly two ordered `update(receiveTime, size, false)` calls, no more (AcknowledgedBitrateEstimatorTest.kt:67-87).
2. `ExpectFastRateChangeWhenLeftAlr`: with `setAlrEndedTime` one millisecond after the first arrival, the sequence is update, one `expectFastRateChange()`, update — the flag fires once, before the second packet (AcknowledgedBitrateEstimatorTest.kt:89-109).
3. The `ReturnBitrate` pass-through test is disabled upstream because MockK loops on it (AcknowledgedBitrateEstimatorTest.kt:111-123); port the assertion without a mock.

## Rust design

Port as `crates/bridge::bwe::acknowledged_bitrate_estimator::tests`. Replace the spy with a `BitrateEstimator` trait implementation that records calls into a `Vec`; assert the recorded sequence equals the expected vector. The two-scenario table drives one shared `createFeedbackVector()` builder.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::acknowledged_bitrate_estimator::tests` (already in the source record's `tests_to_port`). Vectors worth keeping as fixtures: `kFirstArrivalTimeMs = 10`, `kFirstSendTimeMs = 10`, `kSequenceNumber = 1`, `kPayloadSize = 1` (AcknowledgedBitrateEstimatorTest.kt:60-63); second packet at +10 ms with size +10 (AcknowledgedBitrateEstimatorTest.kt:49-56). No wire fixtures.

## Open questions

none
