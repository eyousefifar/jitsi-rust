---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlockTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlockTest.kt
lang: kt
loc: 96
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP SR, RTCP RR, report block]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
---
## Purpose

Pins the 24-byte reception report block: field parse from a buffer, construction from values, and `writeTo` byte round-trip (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]). SR and RR both embed these; the receiver-side stats path reads them.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpReportBlockTest` (RtcpReportBlockTest.kt:26).
2. Structure (citation-gate pass, grep-verified): see `expectedSsrc` (RtcpReportBlockTest.kt:28), `expectedFractionLost` (RtcpReportBlockTest.kt:29).

## Rust design

Port as unit tests on the Rust report-block struct in `crates/bridge` (`crates/bridge/src/rtcp/report_block.rs` test module): `from_bytes`/`write_to` round-trip plus the extended-sequence-number split.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
