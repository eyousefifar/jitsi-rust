---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt
lang: kt
loc: 254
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweUnittestHelper.kt]]"
---

## Purpose

Unit tests of `DelayBasedBwe`. Port of WebRTC `delay_based_bwe_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt:31-36). It pins probe-cluster detection, capacity-drop reaction, and initial overuse through the `OneDelayBasedBweTest` harness.

## In the system

Acceptance check named in the DelayBasedBwe.kt record's `tests_to_port`. Every scenario runs on the helper (DelayBasedBweUnittestHelper.md), which owns the fake clock, stream generator, probe estimator, and observer; the test file holds only the scenario constants (DelayBasedBweTest.kt:247-253).

## Behavior notes

1. A 5-packet probe burst at 1000 bytes/10 ms (800 kbps) then an 8-packet burst at 5 ms (1600 kbps) both update the observer, and the final estimate exceeds 1500000 bps (DelayBasedBweTest.kt:42-63).
2. Probe arrival faster than send updates nothing; arrival slower than send yields `0.95 * receive-rate ± 10000 bps`, at both 1142 kbps and 4000 kbps scales (DelayBasedBweTest.kt:83-137, 252).
3. Capacity-drop scenarios converge near 1 Mbps ± 180000 in steady state and detect the drop to 500 kbps within `expectedBitrateDropDelta ± 33 ms` — deltas 533, 500, 867 (+30 s clock offset), 933 (-30 s), 533 (wrap) (DelayBasedBweTest.kt:169-187; DelayBasedBweUnittestHelper.kt:404-470).
4. Initial overuse: a 300 kbps stream on 200 kbps capacity at 90 fps produces overuse within 40 frames, landing above 0.8x but below 1.0x of capacity (DelayBasedBweTest.kt:211-244).

## Rust design

Port as `crates/bridge::bwe::delay_based_bwe::tests`. Port the helper first (its own record), then keep these scenarios one-to-one; the `generateAndProcessFrame` loop maps directly.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::delay_based_bwe::tests`. Vectors to keep: `kNumProbesCluster0 = 5`, `kNumProbesCluster1 = 8`, `kPacingInfo0 = (0, 5, 2000)`, `kPacingInfo1 = (1, 8, 4000)`, `kTargetUtilizationFraction = 0.95` (DelayBasedBweTest.kt:247-253); converge bitrate 730000 bps, 617 RTP-timestamp iterations, drop deltas above. No wire fixtures.

## Open questions

none
