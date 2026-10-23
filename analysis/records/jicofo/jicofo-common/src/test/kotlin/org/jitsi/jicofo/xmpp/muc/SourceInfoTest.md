---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt
lang: kt
loc: 89
kind: test
priority: 2
target: focus
subsystem: focus.muc
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]]"

---
## Purpose

Spec for parsing the `SourceInfo` presence extension JSON into per-source mute/media-type entries.

## In the system

Tests [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfo.kt]] `parseSourceInfoJson`, the mute-signaling channel clients push through MUC presence.

## Behavior notes

1. Empty string, invalid JSON, and wrong-typed fields throw `IllegalArgumentException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt:26-47).
2. `{}` parses to an empty set; entries derive media type from the `-{a,v,d}N` suffix unless an explicit `mediaType` overrides it, and `videoType: desktop` maps to `VideoType.Desktop` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt:48-77).
3. Suffix inference: `-a0` audio, `-v0` video, `-d0` and bare IDs give null media type; explicit `mediaType` wins over the suffix (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt:78-87).

## Rust design

Port as a serde deserializer plus the suffix-inference rule in `crates/focus`. Muted defaults to true for entries with no `muted` field (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt:71).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the four-entry JSON at jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/SourceInfoTest.kt:52-67 and the suffix table at 79-86.

## Open questions

none.
