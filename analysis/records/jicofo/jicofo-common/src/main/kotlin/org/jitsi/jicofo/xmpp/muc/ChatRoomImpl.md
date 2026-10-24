---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt
lang: kt
loc: 906
kind: source
priority: 1
target: focus
subsystem: focus.muc
status: done
decision: port
risk: medium
requirements: [R-fc-002, R-fc-008, R-xs-010]
touchpoints: ["MUC presence (XEP-0045)", "muc#roominfo_* form fields", "muc#roomconfig_whois", "MUCUser status 307", "room destroy", "SourceInfo presence (jabber:client)", "jitsi_participant_* presence"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 3
tests_to_port:
  - "jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt"
fixtures_needed: ["muc/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomTranslationLanguagesTest.kt]]"
---
## Purpose

The focus-side MUC room implementation: it joins the room, parses every occupant presence into `ChatRoomMemberImpl` state, keeps mute and visitor counters, maintains the focus's own outbound presence for extension updates, applies room metadata, and fires `ChatRoomListener` events. Deep material: [ChatRoomImpl-notes.md](ChatRoomImpl-notes.md). This is the server-side counterpart of the client room in [lib-jitsi-meet:modules/xmpp/ChatRoom.ts].

## In the system

Constructed only by `XmppProvider.Muc.createChatRoom`, which rejects duplicate live rooms and chains a new instance behind the previous instance's `leftFuture` via `leavingRooms` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:385-411). `JitsiMeetConferenceImpl` consumes all events and is the only intended `ChatRoomListener` at conference level (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:622-624, 3047-3049). `ChatRoomRoleManager` instances subscribe to the same events to grant ownership (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt:31-56). Invariants: one join and one leave per instance (jicofo:.../ChatRoomImpl.kt:156, 159); all presence processing runs in order on `xmppTaskQueue` (119-132, 778-784); counters change only under the `membersMap` lock (663-676, 815-830).

## Behavior notes

1. Join sequence (`joinAs`): enqueue a task that awaits `roomJoinedLatch`, build `myOccupantJid`, wait for the previous instance to leave (`replyTimeout + 5 s` bound), register listeners, `createOrJoin`, fetch the config form, submit `muc#roomconfig_whois=anyone` so clients can recognize the focus JID, then return `ChatRoomInfo(meetingId, mainRoomJid)` (jicofo:.../ChatRoomImpl.kt:412-451).
2. With `muc#roominfo_conference_presets_service_enabled`, the join blocks up to 10 s on `roomMetadataLatch`; on timeout it continues without metadata (jicofo:.../ChatRoomImpl.kt:437-444, 105-110).
3. `setRoomMetadata` runs outside the queue while the room is still joining, then through the queue afterwards (jicofo:.../ChatRoomImpl.kt:453-461). The update sets lobby/visitors/moderators/participants lists, transcription, translation, recording params, and `asyncTranscription`, and fires `startMutedChanged`, `transcribingEnabledChanged`, `audioTranslationRequestsChanged`, and `translationLanguagesChanged` events (463-495).
4. Visitor translation languages come as one comma-separated string in metadata; an empty string clears the set (jicofo:.../ChatRoomImpl.kt:890-905).
5. The presence interceptor strips the MUC-initial `<x/>` from outgoing available presence and snapshots it as `lastPresenceSent`. Sending `<x/>` again would make the MUC service re-send every occupant's presence; unavailable presence is never used as an update base (jicofo:.../ChatRoomImpl.kt:169-188).
6. Presence updates: `setPresenceExtension` replaces by QName and always sends; `addPresenceExtensionIfMissing` sends nothing when the QName exists; removal and bulk add go through `modifyPresenceExtensions`, which refuses an unavailable base (jicofo:.../ChatRoomImpl.kt:580-654). Stanza send happens outside the lock (594, 610, 619, 626).
7. Join/leave detection is purely presence-based: available presence from an unknown full JID joins a member; unavailable presence from a known one leaves it; MUC status 307 routes to `kicked` (jicofo:.../ChatRoomImpl.kt:722-772, 833-849).
8. Own presence: unavailable plus affiliation/role `none` triggers `leave()` (with destroy reason and alt-jid logged); otherwise `localRoleChanged` fires (jicofo:.../ChatRoomImpl.kt:694-714).
9. Mute counters: `addMember`/`removeMember` adjust `audioSendersCount`/`videoSendersCount` from the member's current mute flags, under the `membersMap` lock (jicofo:.../ChatRoomImpl.kt:663-676, 815-830); `ChatRoomMemberImpl.updateSourceInfo` adjusts them on later presence (ChatRoomMemberImpl.kt:127-142).
10. `visitorCount` = locked `visitorMemberCount` + `PendingCount` of visitors invited within `vnodeJoinLatencyInterval` but not yet seen (jicofo:.../ChatRoomImpl.kt:97-99, 146-148; jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt).
11. `isAllowedInMainRoom` returns true when the `participants` list is absent (open room); otherwise only IDs in `moderators`/`participants` (user or group ID) are allowed (jicofo:.../ChatRoomImpl.kt:270-298).
12. AV moderation state is per media type: `enabled` plus a string whitelist; a JID may unmute when moderation is off or its string form is whitelisted (jicofo:.../ChatRoomImpl.kt:872-888). Wire enforcement lives in `AvModerationHandler` (R-fc-008).
13. `grantOwnership` hand-builds a `muc#admin` MUCAdmin IQ because Smack uses the wrong namespace; the member's bare JID is required and failures (timeout, not-connected) are logged only (jicofo:.../ChatRoomImpl.kt:551-576).
14. Leave is once-only: remove listeners, invoke `leaveCallback`, close the queue and latches, then run Smack `leave()` on the IO pool; if never joined, send an explicit unavailable presence to `myOccupantJid` so the server-side room does not leak (jicofo:.../ChatRoomImpl.kt:497-539).
15. `leftFuture` completes only after this instance and the previous chained instance have finished leaving (jicofo:.../ChatRoomImpl.kt:166, 542-549).
16. Presence with an error child is dropped (jicofo:.../ChatRoomImpl.kt:786-790).

## Rust design

One `ChatRoomImpl` struct per room, held by the `XmppProvider` room map as `Arc`. Replace the four Smack listeners and the interceptor with one ordered per-room task fed by the connection's presence stream (tokio mpsc, unbounded like upstream's `Integer.MAX_VALUE` queue but with a documented cap decision). State: `members: HashMap<EntityFullJid, ChatRoomMemberImpl>`, cached counters, `last_presence: Option<PresenceBuilder>` guarded by the room's single processing task (no mutex needed once all mutation is task-local). `room_metadata_latch` and `room_joined_latch` become `tokio::sync::Notify`/watch channels with the same 10 s timeout (fact 2). `previousInstanceLeft`/`leftFuture` chain becomes a `JoinSet`/`oneshot` chain to keep create-after-leave safe. `grantOwnership` builds the `muc#admin` IQ with `crates/protocol` types; keep the namespace `muc#admin`, not Smack's. Error handling matches fact 13: log-only, no retries.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `members` getter currently copies the map under lock on every call (jicofo:.../ChatRoomImpl.kt:135-136); expose snapshots only where consumers iterate, and keep O(1) counters for stats | Removes a list allocation per poll; visible in 500-occupant rooms with per-second stats | low | Checklist item 1: allocation per message during join storms; counters already exist (fact 9). |
| Parse `MUCUser` once per presence and reuse it for 307/destroy detection (upstream parses twice: `MUCUser.from` in processOtherPresence 756 and via extension lookup in processOwnPresence 695) | One XML subtree decode per presence | low | Checklist item 2: same stanza parsed twice per event; join storms multiply it. |
| Keep the single ordered queue but avoid `SyncEventEmitter`'s per-event handler-list traversal; dispatch to one registered consumer | Removes listener-list walk per presence event | low | Checklist item 3: event fan-out is per-presence; upstream registers multiple listeners (conference + role manager). |

Checklist (docs/10-performance-playbook.md#5): no syscalls or media here; locks exist only around `membersMap`; at 10x room size the cost is per-presence XML decode, bounded by the queue.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImplTest.kt` (join gating, member events, counters). Fixtures (`muc/`): config form with `muc#roominfo_*` fields, self-presence with role/affiliation, member join/leave/kick (307) triple, room-destroy presence, and a room-metadata presence driving facts 3-4. Fixtures also gate `risk: medium`.

## Open questions

1. Smack `createOrJoin` retry/timeout semantics on no server response are not visible from this file; resolve against the Smack 4.4 sources or the join-timeout behavior test. blocked: Smack createOrJoin retry/timeout internals (Smack 4.4 sources not cloned)
2. `muc.getOccupant` network cost (it may disco the room) is a Smack detail; confirm before porting the lazy `jid` lookup in ChatRoomMemberImpl. Unverified. blocked: Smack muc.getOccupant network-vs-cache behavior (Smack 4.4 sources not cloned)
