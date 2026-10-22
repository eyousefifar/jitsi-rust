---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt
lang: kt
loc: 105
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [REMB]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt]]"
---

## Purpose

Acceptance test for `RemoteBandwidthEstimator` (REMB generation): signaling-gated feedback, bitrate growth, and receiver-SSRC reporting.

## In the system

Tests `RemoteBandwidthEstimator.createRemb` over packets from `RtpPacketGenerator` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]], [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt]]). Signaling is expressed via `Vp8PayloadType(100, …, rtcpFb=setOf("goog-remb"))` and the ABS_SEND_TIME extension mapping.

## Behavior notes

1. REMB is enabled only when some payload type signals "goog-remb" and TCC is not also signaled: with only "transport-cc", or with both payload types, `createRemb` returns null (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt:58-72).
2. With REMB enabled, 15 s of 0.5 mbps traffic yields a REMB with bitrate > 0 and `ssrcs == [1234]` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt:73-84).
3. Feeding 1.5 mbps afterwards grows the estimate above the input bitrate (no jitter, so estimate exceeds receive rate) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt:86-93).
4. Each generated packet gets an abs-send-time extension set from `receivedTime` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt:96-104).

## Rust design

Port as `crates/bridge::pipeline::remote_bandwidth_estimator::tests` using the shared `rtp_packet_generator` test support. Express signaling as the Rust payload-type/extension config structs; drive with the deterministic `Clock`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::remote_bandwidth_estimator::tests`. Vectors: the two signaling tables (remb-only, tcc-only, both) and the 0.5/1.5 mbps growth pair. No fixtures.

## Open questions

none
