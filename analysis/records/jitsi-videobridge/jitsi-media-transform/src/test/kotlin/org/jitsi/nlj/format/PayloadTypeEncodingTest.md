---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt
lang: kt
loc: 46
kind: test
priority: 2
target: bridge
subsystem: media.format
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
---

## Purpose

Tests `PayloadTypeEncoding.createFrom`: codec name parsing is case-insensitive and maps to the `VP8` enum constant, while unknown names fall back to `OTHER` instead of failing.

## In the system

Acceptance check for the `PayloadType` record's encoding enum. `createFrom` runs once per signaling-time payload-type setup, so its lenient fallback keeps unknown codec names from rejecting a whole media description (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt:27-44).

## Behavior notes

1. "vp8", "vP8", and "Vp8" all parse to the same `PayloadTypeEncoding.VP8` value (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt:28-39).
2. An unrecognized name ("blah") parses to `PayloadTypeEncoding.OTHER`, not an error (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt:41-43).

## Rust design

`decision: port`. Target `crates/bridge::format::payload_type::tests` behind the `PayloadType` port. Map the parse to `PayloadTypeKind::from_name(&str) -> Self` with `Other` as the fallback arm; case-insensitivity via `eq_ignore_ascii_case`. Two assertions, ported verbatim.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]] record's `tests_to_port`. Vector extracts: the three case variants of "vp8" and the fallback input "blah". No fixtures.

## Open questions

none
