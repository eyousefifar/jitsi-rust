---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumberTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumberTest.kt
lang: kt
loc: 90
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
---
## Purpose

Pins the newtype `RtpSequenceNumber`: modular arithmetic, RFC 1982-style comparison, and wrapping ranges (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt]]). Ordered per-endpoint processing and retransmission logic depend on this comparison being exactly right.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtpSequenceNumberTest` (RtpSequenceNumberTest.kt:23).
2. Test-surface anchors (citation-gate pass, grep-verified): `rollover` (RtpSequenceNumberTest.kt:28), `via add-and-assign` (RtpSequenceNumberTest.kt:30).

## Rust design

Rust newtype with `impl Add<i16>` and `Ord` via the half-space offset; port the four comparisons and both range iterators. `wrapping_add`/`wrapping_sub` make the rollover cases direct.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
