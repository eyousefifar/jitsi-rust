---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt
lang: kt
loc: 261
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMapTest.kt]]"
---

## Purpose

Pins `ConferenceSourceMap` set algebra (add, remove, plus, minus), Jingle serialization, the live unmodifiable view, simulcast stripping, and both JSON forms.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]. SourceSignaling builds and diffs these maps on every client source-signaling update. Reuses the shared fixtures from EndpointSourceSetTest (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:222-227,243-245).

## Behavior notes

1. Constructors accept a map, or vararg endpoint-to-set pairs; lookup by JID (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:77-97).
2. `add` merges per-endpoint `EndpointSourceSet` values; duplicates inside a set disappear and FID groups union into `Fid(1,2)+Fid(3,4)` staying separate groups (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:98-118).
3. `remove` is a per-endpoint set difference: removing a subset leaves the remainder `Fid(3,4)` with sources s3,s4; removing unknown sources or unknown endpoints is a no-op (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:120-158).
4. Operators `+` and `-` mirror add/remove on copies (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:160-169).
5. `toJingle` emits one content per media; video sources carry an `SSRCInfo` child whose owner is the endpoint JID; the FID group round-trips via `SsrcGroup.fromPacketExtension` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:170-200).
6. `unmodifiable` is a live view: later `add` calls are visible through it, and its `add`/`remove` throw `UnsupportedOperationException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:201-220).
7. `stripSimulcast` delegates to each endpoint set (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:221-235); `compactJson` emits one key per endpoint id including the bridge (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:236-252); `toJson` produces valid debug JSON (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt:253-259).

## Rust design

Port into the `crates/focus` source-signaling tests. Represent the map as `HashMap<String, EndpointSourceSet>` with add/remove as set-union/difference; the unmodifiable view becomes `&ConferenceSourceMap` (compile-time immutability, so the throw assertions become type-level). Port the endpoint1/endpoint2 fixture sets from this file as the shared fixture module.

## Performance opportunities

None applies. Test file; the source record holds the perf constraints.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. Needs a fake JID/owner string type equivalent; no wire fixtures because Jingle is built in-test.

## Open questions

none.
