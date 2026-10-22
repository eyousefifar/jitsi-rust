---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimationTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimationTest.kt
lang: kt
loc: 194
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, REMB]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---

## Purpose

Unit tests of `SendSideBandwidthEstimation` (loss-based BWE v1 plus receiver/REMB handling). Port of WebRTC `send_side_bandwidth_estimation_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimationTest.kt:30-36). RtcEventLog and field-trial tests are skipped upstream.

## In the system

Acceptance check named in the SendSideBandwidthEstimation.kt record's `tests_to_port`. Every test constructs the estimator with min 10-100 kbps, max 1.5-10 Mbps, and drives it with millisecond cursors (SendSideBandwidthEstimationTest.kt:42-72); no clock mock needed for the port.

## Behavior notes

1. The first receiver estimate (REMB, or delay-based via `updateDelayBasedEstimate`) applies immediately; a second one within 2001 ms is held back by the update throttle, so the target stays at the first value (SendSideBandwidthEstimationTest.kt:42-72).
2. Heavy loss (50/100 packets) lowers the target below the initial 1 Mbps but above the 100 kbps min, publishes `fractionLoss = 128` and rtt 50 ms; a later update without a new receiver block changes nothing (SendSideBandwidthEstimationTest.kt:83-127).
3. `setSendBitrate` overrides a delay-based estimate directly: the forced 2.5 Mbps becomes the target at once (SendSideBandwidthEstimationTest.kt:129-149).
4. Input sanitation and rtt gate: negative loss does not overflow `fractionLoss` (stays 0); `isRttAboveLimit` is true at 5000 ms and false at 1000 ms (SendSideBandwidthEstimationTest.kt:151-192).

## Rust design

Port as `crates/bridge::bwe::send_side_bandwidth_estimation::tests`. The `testProbing(useDelayBased)` parameterized test becomes two calls of one function; `Instant.ofEpochMilli(nowMs)` cursors stay plain integers.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::send_side_bandwidth_estimation::tests`. Vectors to keep: (min, max, send) = (100 kbps, 1.5 Mbps, 200 kbps) and (10 kbps, 10 Mbps, 300 kbps); REMB values 1 Mbps and 1.5 Mbps with the 2001 ms spacing; loss rows (50, 100) and (-1, 100); rtt values 50/1000/5000 ms. No wire fixtures.

## Open questions

none
