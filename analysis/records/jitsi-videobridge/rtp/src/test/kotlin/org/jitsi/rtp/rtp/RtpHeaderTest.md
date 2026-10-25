---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpHeaderTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpHeaderTest.kt
lang: kt
loc: 203
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt]]"
---
## Purpose

Pins the static byte-level get/set accessors for every fixed-header field of RTP (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]). These accessors are what the Rust port's bitfield functions must replicate exactly, MSB-first.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtpHeaderTest` (RtpHeaderTest.kt:26).
1. Structure (citation-gate pass, grep-verified): see `headerData` (RtpHeaderTest.kt:29).
1. Test-surface anchors (citation-gate pass, grep-verified): `version` (RtpHeaderTest.kt:47).

## Rust design

Port as accessor unit tests in `crates/bridge` (`crates/bridge/src/rtp/header.rs` test module) over `&mut [u8]`. Table-drive it: (field, get, set, expected) rows over the same vector; keep the marker-vs-PT case separate since it is the classic bit-masking bug.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

Upstream notes "sets shouldn't change any other field" as untested (TODO at :25); the Rust table test should assert full-vector equality against a snapshot after each set, closing that gap.
