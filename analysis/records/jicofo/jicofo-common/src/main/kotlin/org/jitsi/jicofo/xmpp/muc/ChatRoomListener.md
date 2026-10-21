---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt
lang: kt
loc: 50
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: low
requirements: [R-fc-002]
touchpoints: ["MUC presence (XEP-0045)"]
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
---

## Purpose

The event interface of the focus-side MUC room (R-fc-002). All methods have default bodies, so subscribers implement only what they need (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt:21-47). `DefaultChatRoomListener` exists only to avoid `@JvmDefault` (ChatRoomListener.kt:49-50).

## In the system

`ChatRoomImpl` fires all events synchronously through a `SyncEventEmitter` on the room's presence-queue thread (jicofo:.../ChatRoomImpl.kt:303, 345-349). Subscribers: `JitsiMeetConferenceImpl` (conference lifecycle, member join/leave/kick, role and mute-count events) and `ChatRoomRoleManager` variants (`AutoOwnerRoleManager`, `AuthenticationRoleManager`) which react to `memberJoined`, `memberLeft`, `memberKicked`, and `localRoleChanged` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:36-37, 66-87, 146-164).

## Behavior notes

1. Member events: `memberJoined`, `memberKicked`, `memberLeft`, `memberPresenceChanged` carry the `ChatRoomMember` (ChatRoomListener.kt:22-25).
2. `roomDestroyed(reason)` maps the MUC destroy presence (ChatRoomListener.kt:27; jicofo:.../ChatRoomImpl.kt:866-870).
3. `startMutedChanged(audio, video)` comes only from room metadata, not presence (ChatRoomListener.kt:28; jicofo:.../ChatRoomImpl.kt:477-479).
4. `localRoleChanged(newRole)` fires for the focus occupant, including the initial role at join (ChatRoomListener.kt:29; jicofo:.../ChatRoomImpl.kt:700-713).
5. `numAudioSendersChanged`/`numVideoSendersChanged` fire only when the counter value actually changes (ChatRoomListener.kt:30-31; jicofo:.../ChatRoomImpl.kt:306-315).
6. `transcribingEnabledChanged` is true only when metadata has `recording.transcribingEnabled` and `asyncTranscription` together (ChatRoomListener.kt:32; jicofo:.../ChatRoomImpl.kt:484-489).
7. `audioTranslationRequestsChanged` carries the sender-endpoint-id to requested-languages map from metadata (ChatRoomListener.kt:35-37).
8. `translationLanguagesChanged` is a recompute signal only: "The new set is not passed: read it from [ChatRoom.getTranslationLanguages] ... The event only says 'recompute' -- it can fire when the union is in fact unchanged" (ChatRoomListener.kt:39-46).

## Rust design

Port as a Rust trait with default no-op methods, or better as an enum event (`enum ChatRoomEvent`) delivered to registered consumers. Keep the synchronous, ordered dispatch of upstream: events must be observed in presence order, because `AutoOwnerRoleManager` elects owners from join/leave sequences. One emitter trait object per room is enough; drop the `DefaultChatRoomListener` shim.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Deliver an enum event to a small fixed subscriber list instead of walking a listener collection per event | Removes per-event collection traversal; events run once per presence stanza | low | Checklist item 3: dispatch cost is per presence; upstream walks and copies the handler list on `removeAllListeners` (jicofo:.../ChatRoomImpl.kt:349). |

docs/10 S1-S9 do not apply: no packets, media, or syscalls here.

## Tests and fixtures

No upstream test for the interface itself; event semantics are covered by `ChatRoomImplTest.kt` and role-manager tests. Fixture set `muc/` drives each event once (join, kick, destroy, metadata).

## Open questions

none
