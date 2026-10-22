---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt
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
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt]]"
---

## Purpose

Unit tests of `AimdRateControl`. Port of WebRTC `aimd_rate_control_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt:32-36). It pins the increase rate, back-off fraction, and bandwidth-period bounds of the AIMD controller.

## In the system

Acceptance check named in the AimdRateControl.kt record's `tests_to_port` (and repeated in LinkCapacityEstimator.md and BweDefines.md). Nine active tests; nine field-trial-dependent WebRTC tests are skipped (AimdRateControlTest.kt:182-190) and stay skipped in the port.

## Behavior notes

1. Near-max increase rate floors at 4 kbps for a 30 kbps estimate and is 5 kbps at 90 kbps (and at 60 kbps with 100 ms rtt) (AimdRateControlTest.kt:50-67).
2. After overuse at 300 kbps the increase rate is 14000 ± 1000 bps and the period is the 3 s default; a typical drop from 264 kbps converges to 0.85*acked-5 kbps with a 4 s period (AimdRateControlTest.kt:69-76, 119-136).
3. A normal-usage loop for 20 s at 10 kbps acked rate bounds the estimate at `1.5 * acked + 10 kbps`; halving the acked rate does not lower the estimate (AimdRateControlTest.kt:78-109).
4. Expected bandwidth period clamps to [2 s, 50 s] (`kMinBwePeriod`, `kMaxBwePeriod`) (AimdRateControlTest.kt:41-43, 138-161).

## Rust design

Port as `crates/bridge::bwe::aimd_rate_control::tests`. The time loop (`now += 100.ms` for 20 s) becomes a plain counter over `Duration`; no mock clock is needed because the controller takes `Instant` arguments.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::aimd_rate_control::tests`. Vectors to keep: `kInitialTime = 123456 ms`, periods 2/3/50 s, `kFractionAfterOveruse = 0.85` (AimdRateControlTest.kt:39-46); 30/90/60/300/264/216 kbps estimates with expected increase rates 4/5/5/14/12 kbps; the 5 s initialization deadline plus 1 ms (AimdRateControlTest.kt:163-179). No fixtures.

## Open questions

none
