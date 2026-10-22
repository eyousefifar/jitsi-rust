---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt
lang: kt
loc: 80
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [VP8, VP9]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
---

## Purpose

Table-driven tests for the four VP8/VP9 extended-picture-id and TL0PICIDX delta helpers used by projection rewriters to compute and apply wrap-aware sequence-like deltas.

## In the system

Acceptance check for the `VpxUtils` record. These helpers run per projected VP8/VP9 packet, so their wrap arithmetic must be exact for the rewriters (R-mx-007) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt:27-78).

## Behavior notes

1. `getExtendedPictureIdDelta(a,b)` returns the signed 15-bit delta near zero, handling both directions and equal ids: (1,10)->-9, (10,1)->9, (1,32760)->9, (32760,1)->-9, (1234,1234)->0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt:29-37).
2. `applyExtendedPictureIdDelta` is the inverse: (10,-9)->1, (1,9)->10, (32760,9)->1, (1,-9)->32760, delta 0 is identity (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt:43-50).
3. `getTl0PicIdxDelta`/`applyTl0PicIdxDelta` do the same over the 8-bit TL0PICIDX space with wrap at 256: (1,250)->7, (250,1)->-7, and apply inverts (250,7)->1, (1,-7)->250 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt:56-76).

## Rust design

`decision: port`. Target `crates/bridge::codec::vpx::tests` behind the `VpxUtils` free-function port. Port the tables as `#[test]` loops over `(a, b, expected)` triples with plain `i32`/`u8` signatures; the wrap boundary cases (32760, 250) are the ones that catch sign-shift mistakes.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: the four 5-row delta tables quoted in the behavior notes — port them verbatim as the fixture set. No wire fixtures.

## Open questions

none
