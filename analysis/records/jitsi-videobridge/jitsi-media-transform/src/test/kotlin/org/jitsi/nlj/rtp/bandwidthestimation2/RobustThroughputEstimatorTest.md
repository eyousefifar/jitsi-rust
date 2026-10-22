---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimatorTest.kt
lang: kt
loc: 524
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt]]"
---

## Purpose

Unit tests of `RobustThroughputEstimator`, the default acknowledged-bitrate engine. Port of WebRTC `robust_throughput_estimator_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimatorTest.kt:69-74). Eleven tests pin windowing, loss, reordering, and clock-jump behavior.

## In the system

Acceptance check named in the RobustThroughputEstimator.kt record's `tests_to_port`. `FeedbackGenerator` runs two independent clocks (send from 100000 ms, receive from 10000 ms) and spaces packets by `size / rate` (RobustThroughputEstimatorTest.kt:36-67); port it as the shared Rust fixture.

## Behavior notes

1. No estimate until `required_packets` arrive: 9 packets give null, the 10th gives exactly the send rate; the estimate stays exact while rates hold (RobustThroughputEstimatorTest.kt:88-125).
2. Estimate adaptation: rising 100000 -> 200000 bytes/s moves the estimate up monotonically (bounded by the new send rate), falling to 50000 moves it down; both then stabilize at the new rate (RobustThroughputEstimatorTest.kt:127-208).
3. Caps: the estimate is the receive rate (±5 percent) when the receive rate is lower, the send rate when the send rate is lower; a 250 ms receive-clock gap plus a 600000 bytes/s burst with a 500 ms window must not drop the estimate (RobustThroughputEstimatorTest.kt:210-307).
4. Degradation handling: 50 percent loss halves the estimate; reordered and deeply delayed feedback recover to the exact send rate once complete; a receive clock moving backwards resets the state; a 60 s pause invalidates the estimate until the window refills (RobustThroughputEstimatorTest.kt:309-522).

## Rust design

Port as `crates/bridge::bwe::robust_throughput_estimator::tests`. The generator is a struct with two `Instant` fields and a sequence counter; loss is modeled by setting `receiveTime = Instant.MAX` then sorting. All tolerances are ±5 percent except where noted.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::robust_throughput_estimator::tests`. Vectors to keep: packet sizes 1000 bytes, rates 100000/200000/50000/25000/600000 bytes/s, the 10-packet required-count boundary, `minWindowDuration = 500 ms` for DelaySpike and DeepReordering, the ±2 s backwards clock step, and the 60 s pause. No wire fixtures.

## Open questions

none
