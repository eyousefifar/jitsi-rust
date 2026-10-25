---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacketTest.kt
lang: kt
loc: 228
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP SR, sender info]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
---
## Purpose

Pins RTCP Sender Report parse, the compact-NTP derivation, `cloneWithoutReportBlocks`, and the report-count bound (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]). `cloneWithoutReportBlocks` is on the bridge send path: SRs are rebuilt per interval from the previous one.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpSrPacketTest` (RtcpSrPacketTest.kt:28).
2. Structure (citation-gate pass, grep-verified): see `expectedSenderInfo` (RtcpSrPacketTest.kt:31), `reportBlock1` (RtcpSrPacketTest.kt:39).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/sr.rs` test module): parse the vector, assert the seven field values including the compact-NTP formula, then port `clone_without_report_blocks` returning a fresh `Bytes` of 32 bytes.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

Upstream leaves SR-with-report-blocks serialization untested (commented code at :108-120, :187-214); the Rust port should add a golden-bytes SR with two blocks.
