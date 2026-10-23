---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt
lang: kt
loc: 125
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"

---
## Purpose

Spec for parsing and validating the `translation_language` presence property per member.

## In the system

Covers acceptance of BCP-47-style codes, strict rejection of injection-shaped values, and updates across presence changes.

## Behavior notes

1. Absent or blank gives null; 2- and 3-letter codes are accepted; region subtags are kept verbatim; surrounding whitespace is trimmed (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt:55-73).
2. Rejections: single letters, over-long primary subtags, very long values, newlines (log-forging), markup, spaces, non-language strings (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt:76-99).
3. A later presence updates the language; removing the element or clearing the value clears it (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt:102-121).

## Rust design

Port as a validated `LanguageCode` newtype in `crates/focus` with a `validate(str) -> Option<Code>` parser; rejection on newline or markup is a security property.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the accepted set (en, fra, en-US) and the rejection set (single letter, over-long subtag, newline, markup, space, gibberish) at jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberTranslationLanguageTest.kt:55-99.

## Open questions

none.
