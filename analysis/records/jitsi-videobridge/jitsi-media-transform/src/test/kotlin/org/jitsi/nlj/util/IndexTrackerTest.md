---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt
lang: kt
loc: 293
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
---

## Purpose

Acceptance test for the four unwrapping index trackers: RTP sequence (16-bit), Long (configurable bits), picture id (15-bit), and RTP timestamp (32-bit). Each must extend cyclic values into monotonic indices, reject out-of-range input, and support reset.

## In the system

Tests `RtpSequenceIndexTracker`, `LongIndexTracker(16)`, `PictureIdIndexTracker`, `RtpTimestampIndexTracker` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]).

## Behavior notes

1. Range validation: values outside `[0, 2^n)` throw on `update`, `interpret`, and `resetAt` — invalid sets `{-1, 0x1_0000, 0x1000_0000}` for 16-bit, the same for Long(16), `{-1, 0x8000, 0x1000_0000}` for picture id, `{-1, 0x1_0000_0000, 0x100_0000_0000}` for timestamp (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt:33-47, 102-116, 169-183, 228-242).
2. Roll-forward vectors (16-bit): `65000, 65001, 2` gives index `0x1_0000 + 2`; then 65002 still maps to plain 65002 (older cycle); an older 64000 maps to itself (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt:49-77).
3. `resetAt(65002)` after `65000, 65001, 2` re-bases so the next `update(65002)` returns `2*0x1_0000 + 65002`; identical script for Long(16) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt:87-96, 156-165).
4. Picture id uses modulus 0x8000 (`32000, 32001, 2 -> 0x8000 + 2`); timestamp tracker with base 4000000000 rolls `2000 -> 0x1_0000_0000 + 2000`, and a 35537-step sweep never yields a negative index in any tracker (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt:166-291).

## Rust design

Port as `crates/bridge::util::index_tracker::tests`, ideally one generic `IndexTracker<const BITS: u32>` plus the timestamp variant, so the four test bodies collapse into one parameterized suite over (modulus, vector set).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::index_tracker::tests`. Vectors: the three roll scripts, the four invalid-value sets, and `resetAt` re-basing. No fixtures.

## Open questions

none
