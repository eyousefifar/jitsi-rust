---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacketTest.kt
lang: kt
loc: 113
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP RR]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
---
## Purpose

Pins RTCP Receiver Report parse and the report-count bound (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]). The bridge's REMB carrier and receiver stats ride the RR.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpRrPacketTest` (RtcpRrPacketTest.kt:27).
2. Test-surface anchors (citation-gate pass, grep-verified): `creation` (RtcpRrPacketTest.kt:90), `from a buffer` (RtcpRrPacketTest.kt:91).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/rr.rs` test module): builder -> parse round trip and the 32-block overflow returning an error.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

Upstream never asserts RR serialization byte-for-byte (the TODO at :61); the Rust port should close that gap with a golden-bytes test instead of inheriting it.
