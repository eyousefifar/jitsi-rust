---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimatorTest.kt
lang: kt
loc: 138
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
---

## Purpose

Unit tests of `TrendlineEstimator`, the delay-gradient detector at the core of the delay-based BWE. Port of WebRTC `trendline_estimator_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimatorTest.kt:25-30). Four scenarios pin the three `BandwidthUsage` states plus small-packet handling.

## In the system

Acceptance check named in the TrendlineEstimator.kt and DelayIncreaseDetectorInterface.kt records' `tests_to_port`. `OneTrendlineEstimatorTest` feeds 25 packets through `update` and stops at the first state change (`runTestUntilStateChange`, TrendlineEstimatorTest.kt:31-71); port this driver as the shared Rust helper.

## Behavior notes

1. Equal send and receive pacing (both 20 ms) keeps the state `kBwNormal` through all 25 packets (TrendlineEstimatorTest.kt:75-85).
2. Receive pacing 10 percent slower (22 ms) flips the state to `kBwOverusing` and it stays there; 15 percent faster (17 ms) flips to `kBwUnderusing` (TrendlineEstimatorTest.kt:87-113).
3. 100-byte packets are included by default and still detect overuse — the small-packet filter must stay off (TrendlineEstimatorTest.kt:115-127).
4. `PacketTimeGenerator` produces `initialClock + timeBetweenPackets * idx`, with clocks 123456789 (send) and 987654321 (receive) (TrendlineEstimatorTest.kt:76-78, 131-138).

## Rust design

Port as `crates/bridge::bwe::trendline_estimator::tests`. The generators become closures over an index; `runTestUntilStateChange` is a loop over the two `Vec<i64>` time arrays asserting the transition target and the full-25-packet count.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::trendline_estimator::tests`. Vectors to keep: `kPacketCount = 25`, `kPacketSizeBytes = 1200`, packet size 100 for the small-packet case, spacing multipliers 1.0 / 1.1 / 0.85 on 20 ms, and the two clock bases (TrendlineEstimatorTest.kt:67-70, 76-78). No fixtures.

## Open questions

none
