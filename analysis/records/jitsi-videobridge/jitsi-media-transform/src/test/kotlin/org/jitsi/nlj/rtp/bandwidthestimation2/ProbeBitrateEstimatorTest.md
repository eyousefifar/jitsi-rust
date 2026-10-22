---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimatorTest.kt
lang: kt
loc: 261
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
---

## Purpose

Unit tests of `ProbeBitrateEstimator`. Port of WebRTC `probe_bitrate_estimator_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimatorTest.kt:32-36). Thirteen tests pin probe-cluster validation and the send/receive rate math.

## In the system

Acceptance check named in the ProbeBitrateEstimator.kt record's `tests_to_port`. `TestProbeBitrateEstimator.addPacketFeedback` stamps every packet against `kReferenceTime = Instant.ofEpochSecond(1000)` and returns the latest measured rate (ProbeBitrateEstimatorTest.kt:44-59); port it as a Rust harness struct.

## Behavior notes

1. A valid cluster (4 packets, 1000 bytes, 10 ms spacing) measures 800000 ± 10 bps; fewer than `kDefaultMinProbes = 5` packets or fewer than `kDefaultMinBytes = 5000` bytes yields null (ProbeBitrateEstimatorTest.kt:69-97, 259-260).
2. Receive-rate caps and rejects: a receive burst 2x faster than send (TooFastReceive) returns null; a slow receive returns `0.95 * 320000 bps`; all packets arriving at one timestamp (burst) returns null (ProbeBitrateEstimatorTest.kt:128-168, 261).
3. Cluster hygiene: clusters older than the current one are ignored (a stray packet 6 s later returns null); the last-sent and first-received packet sizes are excluded from the rate; a new cluster resets the accumulated state (ProbeBitrateEstimatorTest.kt:170-236).
4. `fetchAndResetLastEstimatedBitrate` returns the estimate once, then null (ProbeBitrateEstimatorTest.kt:238-255).

## Rust design

Port as `crates/bridge::bwe::probe_bitrate_estimator::tests`. The harness holds `measured: Option<Bandwidth>`; feedback rows are `(cluster_id, size, send_ms, recv_ms)` tuples, so the whole suite compresses into table-driven tests.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::probe_bitrate_estimator::tests`. Vectors to keep: `kDefaultMinProbes = 5`, `kDefaultMinBytes = 5000`, `kTargetUtilizationFraction = 0.95` (ProbeBitrateEstimatorTest.kt:259-261); the (send, receive) millisecond tables per scenario, and expected values 800000, 120000, 100000000 ± 10, `0.95*320000`, `0.95*480000`, 640000, `0.95*1200000` ± 10 bps. No wire fixtures.

## Open questions

none
