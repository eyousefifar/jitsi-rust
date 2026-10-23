---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt
lang: kt
loc: 354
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"

---
## Purpose

Main behavior spec for `ChatRoomImpl`: joining, member tracking, kicks, visitors, mute counts, A/V moderation, and leaving.

## In the system

Drives [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]] with `MockXmppConnection` and mock Smack MUC objects. Member presence handling here feeds conference membership throughout jicofo.

## Behavior notes

1. Join happens exactly once; a second `join()` throws `IllegalStateException` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:169-187).
2. A new instance waits for the previous instance's leave before joining, and gives up after `replyTimeout` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:188-213).
3. Join is refused while Smack reports the MUC already joined (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:214-219).
4. Presence updates are built on an available presence, never on an unavailable one (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:220-235).
5. Member presence creates members, repeated presence is idempotent, unavailable presence fires memberLeft, and status 307 fires memberKicked instead (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:237-276).
6. MUC role `visitor` maps to `MemberRole.VISITOR` and is counted separately (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:277-287).
7. `audioSendersCount` tracks SourceInfo mute state and drops when the sender mutes or leaves (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:288-301).
8. A/V moderation enable and whitelist gate `isMemberAllowedToUnmute` per media type (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:302-315).
9. `leave()` sends one unavailable presence even when not joined, completes `leftFuture`, and is idempotent (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:316-327); leaving chains on the previous instance (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:328-336).
10. Room metadata sets `visitorsLive` and `participantsSoftLimit` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:337-352).

## Rust design

Port as a `crates/focus` `ChatRoom` actor: presence events in, member-map updates out; kick detection via MUC status 307; join handover via awaiting the predecessor's task. The Smack dependency disappears; the port consumes parsed presence structs from `crates/xmpp`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: presence fixtures with MUCUser extensions, SourceInfo JSON, and status 307 (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt:124-162). Needs `presence/muc-user` XML fixtures in `analysis/fixtures/`.

## Open questions

none.
