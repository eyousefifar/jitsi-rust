---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweUnittestHelper.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweUnittestHelper.kt
lang: kt
loc: 538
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt]]"
---

## Purpose

Test harness for `DelayBasedBwe`, ported from WebRTC `delay_based_bwe_unittest_helper.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweUnittestHelper.kt:43-48). No `FreeSpec` spec of its own; it is infrastructure that DelayBasedBweTest.kt drives.

## In the system

Listed in the DelayBasedBwe.kt record's `tests_to_port` next to the test file. It wires `TestBitrateObserver`, `AcknowledgedBitrateEstimatorInterface.create()`, `ProbeBitrateEstimator`, `DelayBasedBwe`, and the `StreamGenerator` channel model into `OneDelayBasedBweTest` (DelayBasedBweUnittestHelper.kt:170-182).

## Behavior notes

1. `RtpStream.generateFrame` splits a frame into `((bitsPerFrame + 4*kMtu) / (8*kMtu)).coerceAtLeast(1)` packets and stamps send times with `kSendSideOffsetUs = 1000000` (DelayBasedBweUnittestHelper.kt:80-96).
2. `StreamGenerator` simulates a capacity-limited link: per-packet network time is `(8*1000*size + capacityBpus/2) / capacityBpus` and arrival is `max(timeNow + required, prevArrival + required)` (DelayBasedBweUnittestHelper.kt:148-167).
3. `incomingFeedback` routes probe-marked packets through the probe estimator and feeds the delay BWE the acked bitrate plus the fetched probe estimate (DelayBasedBweUnittestHelper.kt:201-225).
4. Harness constants: `kMtu = 1200`, `kAcceptedBitrateErrorBps = 50000`, `kNumInitialPackets = 2`, `kInitialProbingPackets = 5`; clock starts at 100000000 microseconds (DelayBasedBweUnittestHelper.kt:171, 530-537).

## Rust design

Port as `crates/bridge::bwe::delay_based_bwe::testutil`, compiled with `#[cfg(test)]`. Replace `FakeClock` with a mutable `Instant` in the harness struct; `Ref<Long>` becomes `&mut u64` or a `Cell`. The named helpers (`initialBehaviorTestHelper(730000)`, `capacityDropTestHelper(...)`, `testWrappingHelper(...)`) become free functions in the test module taking `&mut Harness`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::delay_based_bwe::testutil` (already in the DelayBasedBwe.kt record's `tests_to_port`). Vectors to keep: the capacity-drop table — steady state 900 kbps over 1 Mbps link ± 180000, reduced 500 kbps link, drop-delta ± 33 ms — and the timestamp-grouping scenario of 15-packet groups at 100 bytes (DelayBasedBweUnittestHelper.kt:404-505). No wire fixtures.

## Open questions

none
