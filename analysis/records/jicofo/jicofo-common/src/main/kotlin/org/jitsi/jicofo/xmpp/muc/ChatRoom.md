---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt
lang: kt
loc: 216
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-008]
touchpoints: ["MUC presence (XEP-0045)", "room-info form fields (muc#roominfo_*)", "muc#roomconfig_whois"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/jicofo/xmpp/BaseBrewery.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt]]"
---
## Purpose

The focus-side MUC room interface (R-fc-002). It hides Smack's `MultiUserChat` behind a jicofo-facing API: join/leave, the member roster, room metadata fields, presence-extension updates, AV moderation state, and listener registration (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:32-204).

## In the system

`XmppProvider.Muc.createChatRoom` is the only factory; it returns a `ChatRoomImpl` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:276, 385-400). The main consumer is `JitsiMeetConferenceImpl`, which implements `ChatRoomListener` and reads `memberCount`, roles, and mute flags for every conference decision (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1066-1069, 1271-1282). `FocusManager` and `ConferenceUtil` read `visitorCount` to pick visitor nodes (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:237; jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt:68-69).

## Behavior notes

1. `members` excludes the local occupant; `memberCount` and `visitorCount` exist as separate accessors "exposed separately for performance (avoid creating a new list just to get the count)" (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:41-54).
2. `visitorCount` also counts visitors invited within `vnode-join-latency-interval` but not yet visible, via `visitorInvited()` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:50-54, 198-200).
3. Room policy fields (`lobbyEnabled`, `visitorsEnabled`, `visitorsLive`, `participantsSoftLimit`, transcription/translation/recording params) are read from the MUC config form and room metadata (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:56-91).
4. `getTranslationLanguages()` is the union of member `translationLanguage`s and `visitorTranslationLanguages`; the pure helper is split out for testability (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:93-106).
5. `isAllowedInMainRoom`/`isPreferredInMainRoom` check only MUC configuration (moderator/participant ID lists), not authentication (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:116-127).
6. `join()` returns `ChatRoomInfo(meetingId, mainRoomJid)` — fields read once from the config form, which "never change" (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:130-134, 206-212).
7. Presence-extension mutation is fine-grained: add-if-missing (no stanza), set (replace by QName, always sends), remove, and bulk add (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:157-172).
8. `queueXmppTask` serializes tasks with respect to XMPP-driven room processing (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:202-203). This ordering guarantee is the record's core invariant.
9. The `isMemberAllowedToUnmute` extension function checks any of a set of media types (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:214-216).

## Rust design

Port as `trait ChatRoom` over one implementation struct in `crates/focus`. Keep the accessor split of fact 1: the Rust room holds `members: HashMap<EntityFullJid, ChatRoomMember>` plus cached counters, so `member_count()`/`visitor_count()` are `usize` reads, not list builds. Keep `queue_xmpp_task` semantics with one ordered per-room task queue (tokio mpsc, fact 8); all presence processing and metadata updates flow through it, so the Rust side needs no `membersMap` lock discipline. Room policy fields become plain fields updated only from the metadata task.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the `memberCount`/`visitorCount`/`audioSendersCount` accessor split instead of returning a members list | O(1) counters replace per-call list allocation; hot in join storms and conference-stat polls | low | Checklist item 1: upstream already names this a performance measure (fact 1); the port must not regress it. |

None of docs/10 S1-S9 apply: no packet, media, or connection-layer work here.

## Tests and fixtures

Interface only; no upstream test ports directly. `decision: port` needs no dedicated tests because behavior tests live on `ChatRoomImplTest.kt` (see the ChatRoomImpl record). Fixture set `muc/` (join presence sequence, config form) covers the form fields of facts 3 and 6.

## Open questions

1. `visitorsEnabled` is nullable (unset vs false distinction matters for visitors logic). Confirm consumers when writing the VisitorsConfig record. Currently unverified beyond the type. resolved: consumers pinned: ConferenceIqHandler.kt:191-193 treats unset (null) as covered by the requireMucConfigFlag branch; the VisitorsConfig record documents the config side
