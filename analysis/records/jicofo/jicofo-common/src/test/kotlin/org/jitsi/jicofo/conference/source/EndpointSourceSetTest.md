---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt
lang: kt
loc: 164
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SsrcGroupTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceTest.kt]]"
---
## Purpose

Pins `EndpointSourceSet` Jingle XML round-trip, simulcast stripping, and the compact JSON wire format used in `jitsi:source-json` signaling.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]. This file also defines the shared fixtures (s1..s7, sim/FID groups, a second endpoint set) that ConferenceSourceMapTest imports (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:132-164).

## Behavior notes

1. `toJingle` then `fromJingle` round-trips the set, and parsing uses the passed owner JID rather than any owner encoded in XML (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:37-43).
2. `toJingle` emits one content per media; video sources and source groups land under the video RtpDescription (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:44-64).
3. `stripSimulcast` keeps only the first source of each SIM group: s1,s2,s3 + sim(1,2,3) leaves s1; a second sim group (4,5,6) additionally leaves s4; FID groups referencing stripped sources are dropped, keeping fid1 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:65-91).
4. `compactJson` emits `[videoSources, videoGroups, audioSources]` where each source is `{"s":<ssrc>}` and each group is `["s",1,2,3]` or `["f",1,4]`; audio groups are omitted entirely (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:92-127).

## Rust design

Port into the `crates/focus` source-signaling tests together with [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMapTest.kt]]. First port the shared fixture block as `tests/source_fixtures.rs`; both suites consume it. The compact-JSON assertions pin the exact serde representation `crates/focus` must produce for clients.

## Performance opportunities

None applies. Test file; the source record holds the perf constraints.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. Fixture block (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSetTest.kt:132-164) is the vector extract worth porting first.

## Open questions

none.
