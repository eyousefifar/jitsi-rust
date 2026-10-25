---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomTranslationLanguagesTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomTranslationLanguagesTest.kt
lang: kt
loc: 65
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"

---
## Purpose

Spec for collecting the union of requested translation languages across members and visitors.

## In the system

Tests `ChatRoomImpl` language aggregation with member doubles and a visitor room.

## Behavior notes

1. Empty when nobody requested; member languages are de-duplicated; members without a request are ignored (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomTranslationLanguagesTest.kt:38-50).
2. Visitor languages join the union and de-duplicate against members'; visitors-only requests still produce the set; no requests at all yields empty (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomTranslationLanguagesTest.kt:51-62).
1. Structure (citation-gate pass, grep-verified): the file declares `ChatRoomTranslationLanguagesTest` (ChatRoomTranslationLanguagesTest.kt:29).

## Rust design

Port as a method on the ported `ChatRoom` in `crates/focus`; the union feeds `setTextTranslationLanguages` and the room-metadata visitors block.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
