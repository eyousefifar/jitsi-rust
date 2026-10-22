---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt
lang: kt
loc: 132
kind: test
priority: 2
target: bridge
subsystem: test.infra
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt]]"
---

## Purpose

A test utility that generates RTP packets at a target bitrate against a `FakeClock`. It is the traffic source for the bandwidth-estimator tests.

## In the system

Constructed by `RemoteBandwidthEstimatorTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt]]). Three constructors: explicit (length, count, interval); from `(bitrate, length, duration)`; from `(bitrate, interval, duration)`. The rate helpers come from `Bandwidth`/`DataSize` extensions (`atRate`, `howMuchCanISendAtRate`).

## Behavior notes

1. From-bitrate mode derives the inter-packet interval as `length.atRate(bitrate)` and count as `duration / interval` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt:59-66).
2. Packets are plain RTP shells: version 2, PT 100 by default, timestamp fixed at 456, `receivedTime` taken from the clock at generation time, sequence numbers incrementing from `startSeq` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt:89-101, 109-114).
3. Generation runs through the `timeline(clock)` helper: emit a packet, then `elapse(interval)` per packet (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt:115-130).

## Rust design

Port as `crates/bridge::test_support::rtp_packet_generator`. Take a `&mut dyn Clock` and a closure `FnMut(RtpPacket)`; derive `count`/`interval` the same way so packet pacing matches upstream. No allocation per packet beyond the owned buffer.

## Performance opportunities

none applies — test-only code, never on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is test infrastructure; its correctness is asserted by the ported `RemoteBandwidthEstimatorTest` and any Rust tests that consume it. No fixtures.

## Open questions

none
