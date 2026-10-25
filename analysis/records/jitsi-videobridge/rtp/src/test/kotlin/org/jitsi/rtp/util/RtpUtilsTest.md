---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/RtpUtilsTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/util/RtpUtilsTest.kt
lang: kt
loc: 120
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumberTest.kt]]"
---
## Purpose

Pins the sequence-number and timestamp arithmetic used across the bridge: deltas, ordering, rollover detection, and the sequence range helper (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]). These table rows are the compatibility contract for every loss-statistics and retransmission decision.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/RtpUtilsTest.kt:25. The Rust port pass replays them.
1. Structure (citation-gate pass, grep-verified): the file declares `RtpUtilsTest` (RtpUtilsTest.kt:24).
1. Test-surface anchors (citation-gate pass, grep-verified): `getSequenceNumberDelta` (RtpUtilsTest.kt:28).

## Rust design

Port as table tests in `crates/bridge` (`crates/bridge/src/util/rtp_utils.rs` test module). Keep the arithmetic functions pure and total (no panics on 0/65535 inputs). Decide deliberately whether Rust reproduces the sequenceNumbersBetween quirk (fact 6) or fixes it; see Open questions.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

The between-range vector at :114-117 omits 65534 while including 65535. Confirm against the upstream implementation before porting; if it is a bug, port the test with the corrected expectation and note the divergence, because wire-visible statistics depend on it.
