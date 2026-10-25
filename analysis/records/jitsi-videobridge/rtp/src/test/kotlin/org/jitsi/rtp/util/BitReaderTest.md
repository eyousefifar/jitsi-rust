---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt
lang: kt
loc: 132
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor, LEB128]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt]]"
---
## Purpose

Pins the MSB-first bit reader used by the AV1 dependency descriptor and VLA parsers: single bits, n-bit fields, skip, LEB128 varints, and the position-cloning needed to parse template rows speculatively (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt]]).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt:24. The Rust port pass replays them.
1. Structure (citation-gate pass, grep-verified): the file declares `BitReaderTest` (BitReaderTest.kt:23).
1. Test-surface anchors (citation-gate pass, grep-verified): `Reading single bits as boolean` (BitReaderTest.kt:38).

## Rust design

Port as unit tests on the Rust `BitReader` in `crates/bridge` (`crates/bridge/src/util/bitreader.rs` test module). `clone(n)` becomes a `Clone`-like method returning a limited reader; error cases become `Result` unwraps asserting the error variant. LEB128 semantics (AV1 spec) must match bit-for-bit.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
