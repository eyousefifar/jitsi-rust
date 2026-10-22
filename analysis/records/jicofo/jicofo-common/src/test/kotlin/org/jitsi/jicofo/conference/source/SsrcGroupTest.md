---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt
lang: kt
loc: 77
kind: test
priority: 2
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: []
touchpoints: ["source-signaling (jitsi:source-json)"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt]]"
---

## Purpose

Pins `SsrcGroupSemantics` parsing/printing, `SsrcGroup` XML round-trip, and the compact JSON encoding.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]] and the semantics enum in [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupSemantics.kt]].

## Behavior notes

1. `fromString` parses semantics case-insensitively (`sim`, `SIM`, `sIM`, `fiD`); an unknown value throws `NoSuchElementException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt:30-39).
2. `toString` prints uppercase `SIM`/`FID` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt:40-43).
3. XML round-trip: semantics plus a list of ssrcs serialize into a `SourceGroupPacketExtension` and parse back equal (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt:45-69).
4. Compact JSON is exact: `["s",1,2,3]` for a SIM group of ssrcs 1-3 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt:71-75).

## Rust design

Port into the `crates/focus` source-signaling tests. Semantics becomes an enum with `FromStr` (case-insensitive, error on unknown) and uppercase `Display`. The vector `["s",1,2,3]` (and `"f"` for FID, exercised in [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt]]) pins the serde format.

## Performance opportunities

None applies. Test file.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2. Port it as the Rust test target named above.

decision: port. Already listed in the source record's `tests_to_port`. No fixtures.

## Open questions

none.
