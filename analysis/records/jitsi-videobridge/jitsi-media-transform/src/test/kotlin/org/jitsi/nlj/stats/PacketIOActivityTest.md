---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt
lang: kt
loc: 81
kind: test
priority: 2
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]"
---

## Purpose

Acceptance test for `PacketIOActivity`, the last-activity timestamps used for endpoint timeout. It pins monotonicity and the two aggregate activity views.

## In the system

Tests the three `Instant` properties of `PacketIOActivity` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]). Uses `FakeClock` to build ordered times.

## Behavior notes

1. The three setters (`lastRtpPacketSentInstant`, `lastRtpPacketReceivedInstant`, `lastIceActivityInstant`) refuse to go backwards; assigning an older time leaves the newer value in place (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt:41-50).
2. `lastRtpActivityInstant` reflects only RTP activity: with sent at t+30s, received at t+35s, ICE at t+45s, it equals the receive time (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt:52-65).
3. `lastOverallActivity` takes the max across RTP and ICE activity (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/PacketIOActivityTest.kt:66-79).

## Rust design

Port as `crates/bridge::stats::packet_io_activity::tests`. In Rust, model the monotonic set as `set_if_newer(&mut Option<Instant>, Instant)` methods and assert the same three facts. The aggregate getters become `max()` over the stored instants.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::stats::packet_io_activity::tests`. Vectors: the backwards-assignment case and the 30s/5s/10s offset triple for the two aggregates. No fixtures.

## Open questions

none
