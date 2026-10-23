---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt
lang: kt
loc: 103
kind: test
priority: 2
target: focus
subsystem: focus.testing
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"

---
## Purpose

Mockk-based `ChatRoom` double with a settable member list, sender counts, and listener dispatch.

## In the system

Test infrastructure used by conference-level specs (JibriDetector, jigasi selection). It replays `ChatRoomListener` callbacks exactly as [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]] would.

## Behavior notes

1. `join()` returns `ChatRoomInfo(meetingId=null, mainRoomJid=null)` so the room is treated as non-breakout (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt:56-58).
2. `addMember` fires `memberJoined` on all captured listeners; `setRole` fires `memberPresenceChanged`; `removeMember` fires `memberLeft` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt:64-102).
3. Sender/visitor counts are plain settable fields, not derived (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt:41-46).

## Rust design

No port. In Rust the real `ChatRoom` is cheap to construct; tests use it directly with injected presence events.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: drop (mock double; replaced by the real type plus event injection in Rust tests).

## Open questions

none.
