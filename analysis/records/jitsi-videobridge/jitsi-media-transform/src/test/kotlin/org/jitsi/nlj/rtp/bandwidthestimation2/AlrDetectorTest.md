---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetectorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetectorTest.kt
lang: kt
loc: 164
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
---

## Purpose

Unit tests of `AlrDetector`. Port of WebRTC `alr_detector_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetectorTest.kt:20-25). It pins when the detector enters and leaves the application-limited region.

## In the system

Acceptance check named in the AlrDetector.kt record's `tests_to_port`. The `SimulateOutgoingTrafficIn` builder feeds `onBytesSent` in 10 ms steps derived from a usage percentage of `kEstimatedBitrateBps` (AlrDetectorTest.kt:53-75); port this builder as a small Rust helper.

## Behavior notes

1. Ninety percent usage for 1 s keeps the detector out of ALR; twenty percent for 1.5 s enters ALR; full-rate traffic for 4 s ends it (AlrDetectorTest.kt:83-109).
2. A short 150 percent spike for 100 ms does not end ALR; sustained 100 percent for 3 s does (AlrDetectorTest.kt:111-136).
3. Lowering the estimate to one fifth keeps ALR active, and continued 20-percent traffic then exits ALR at 50 percent of the new estimate (AlrDetectorTest.kt:138-162).

## Rust design

Port as `crates/bridge::bwe::alr_detector::tests`. The mutable `TimestampHolder` becomes a plain `i64` cursor threaded through the helper; the fluent builder maps to two functions `for_time_ms` / `at_percent_of_estimated_bitrate` plus an explicit `produce_traffic()`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::alr_detector::tests`. Vectors to keep: `kEstimatedBitrateBps = 300000`, start timestamp 1000 ms, `kTimeStepMs = 10`, and the usage/time pairs (90%, 1000 ms), (20%, 1500 ms), (100%, 4000 ms), (150%, 100 ms), (50%, 1000 ms). No fixtures.

## Open questions

none
