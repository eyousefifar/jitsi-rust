---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberDiarizeTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberDiarizeTest.kt
lang: kt
loc: 63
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

Spec for parsing the `jitsi_participant_diarize` presence property into `ChatRoomMember.diarize`.

## In the system

Tiny spec over `ChatRoomMemberImpl.processPresence`.

## Behavior notes

1. Absent element defaults to false (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberDiarizeTest.kt:49-51).
2. `true` parses true; `false` and any non-boolean text parse false (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberDiarizeTest.kt:52-60).
1. Structure (citation-gate pass, grep-verified): the file declares `ChatRoomMemberDiarizeTest` (ChatRoomMemberDiarizeTest.kt:32).

## Rust design

Port as one field in the member-presence parser in `crates/focus`; lenient parse (non-strict boolean).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
