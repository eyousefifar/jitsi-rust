---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt
lang: kt
loc: 79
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt]]"
---

## Purpose

Pins `Source` XML parsing, XML serialization with owner, and the exact compact JSON encoding.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]. Sources are the atoms of source signaling; the compact JSON strings here are wire-visible to clients using jitsi:source-json (docs/04).

## Behavior notes

1. From XML: ssrc, name, `videoType="camera"`, and a `ParameterPacketExtension` named msid all map to the typed fields (`VideoType.Camera`, msid) (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt:30-40).
2. To XML: ssrc, name, videoType string, an msid parameter child, and an `SSRCInfoPacketExtension` with the given owner are all written (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt:41-58).
3. Compact JSON is exact: minimal source is `{"s":1}`; with name and msid `{"s":1,"n":"test-name","m":"msid"}`; with desktop videoType the key `"v":"d"` is appended (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt:59-77).

## Rust design

Port into the `crates/focus` source-signaling tests. Keep the three compact-JSON strings verbatim as the serde serialization contract; field order matters for wire-compat diffs, so serialize with ordered fields.

## Performance opportunities

None applies. Test file.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. No fixtures; XML is built in-test.

## Open questions

none.
