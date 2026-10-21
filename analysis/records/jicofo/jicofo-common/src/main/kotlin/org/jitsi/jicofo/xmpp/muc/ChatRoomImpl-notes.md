# ChatRoomImpl notes

Deeper material for [ChatRoomImpl.md](ChatRoomImpl.md). All citations are `jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:<lines>` unless marked.

## 1. Instance lifecycle and the leave chain

`XmppProvider.Muc` keeps `rooms` (live) and `leavingRooms` (left but still leaving) maps. `createChatRoom` fails with `RoomExistsException` on a live room; otherwise it passes the previous instance's `leftFuture` as `previousInstanceLeft` and a `removeRoom` callback (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:385-411). `removeRoom` moves the room to `leavingRooms` and drops the entry when `leftFuture` completes (XmppProvider.kt:400-411).

Why the chain exists: the Smack `MultiUserChat` object is shared per room JID on one connection. A stale instance's asynchronous `leave()` would remove this instance's listeners and send unavailable presence for the nickname this instance is about to use (ChatRoomImpl.kt:190-196, 380-391). The wait bound is `replyTimeout + 5 s` because a leave takes a full reply timeout when the server is unresponsive (ChatRoomImpl.kt:392-405).

Rust shape: an ordered `leave` chain per room jid — `leaving: HashMap<Jid, oneshot::Receiver<()>>`; join awaits it with a timeout, then replaces it. This preserves the invariant without Smack's shared-object problem.

## 2. The two latches

- `roomJoinedLatch` (ChatRoomImpl.kt:107-110): a queued task awaits it (414), so the whole `xmppTaskQueue` stalls until `joinAs` counts it down (445). Anything submitted through `queueXmppTask` before join completes therefore runs after join.
- `roomMetadataLatch` (105): counted down by `doSetRoomMetadata` (494) or by `leave` (509). Only awaited when the presets feature flag is set in the config form (437-444), 10 s max.

`setRoomMetadata` must bypass the queue while `roomJoinedLatch` is up, because the queue is blocked on the latch the metadata would release — a deadlock otherwise (453-461). Port this as: metadata task runs directly until join completes, then enqueues, exactly as upstream.

## 3. Presence pipeline detail

`processPresence` (Smack `PresenceListener`) enqueues `doProcessPresence` (778-784). Queue capacity is `Integer.MAX_VALUE` with a handler that logs and returns true (never drops) (119-132). Order guarantees: per room, one FIFO. Own vs other dispatch compares `myOccupantJid` to `presence.from` (794-801); a null `myOccupantJid` logs an error but still processes as other presence.

Member join criterion: presence `type=available` and no existing member with that full JID. The comment says the `ParticipantStatusListener#joined` callback is deliberately unused (730-744). Unknown unavailable presence is ignored (member may have been removed already) (739-743).

Event deltas per presence (749-772): `memberJoined` fires after `processPresence` populated the member; `memberLeft`/`kicked` fire instead of `memberPresenceChanged`; every other available presence fires `memberPresenceChanged`; `translationLanguagesChanged` fires when the member's language changed.

## 4. Own-presence edge cases (694-714)

- Unavailable + `affiliation=none` + `role=none`: the room rejected or destroyed. With a `<destroy>` child the reason and alt-jid are logged; both paths call `leave()`.
- Any other own presence fires `localRoleChanged` — including the initial one, "as smack does not fire any initial events". `JitsiMeetConferenceImpl.localRoleChanged` demands OWNER and aborts otherwise (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:3047-3049).

## 5. Counters and the visitor bucket

- `audioSendersCount`/`videoSendersCount` are `observableWhenChanged` fields; only real changes fire events (306-315). Three mutation sites: addMember (668-669), removeMember (822-823), and per-member presence deltas (ChatRoomMemberImpl.kt:127-142). All three must hold the `membersMap` lock; upstream relies on `synchronized(membersMap)` with a FindBugs suppression acknowledging it (74-77, 140-143).
- `visitorMemberCount` counts current VISITOR-role members (670-672, 824-825). `pendingVisitorsCounter` (PendingCount over a 100 ms-bucket RateTracker sized by `vnodeJoinLatencyInterval`) counts invitations that have not materialized; `eventOccurred` is capped at the accumulated invitation count (util/PendingCount.kt). `visitorCount` sums both (146-148). Removing a visitor never decrements the pending count — it expires by time (50-54, 199-200 in the interface docs).

## 6. MucConfigFields (807-813)

| Constant | Form field | Use |
|---|---|---|
| IS_BREAKOUT_ROOM | `muc#roominfo_isbreakout` | gate main-room read |
| MAIN_ROOM | `muc#roominfo_breakout_main_room` | `ChatRoomInfo.mainRoomJid` |
| MEETING_ID | `muc#roominfo_meetingId` | `ChatRoomInfo.meetingId` |
| WHOIS | `muc#roomconfig_whois` | set to `anyone` at join |
| CONFERENCE_PRESET_ENABLED | `muc#roominfo_conference_presets_service_enabled` | gate metadata wait |

These form field names are the wire contract with the Prosody MUC plugins (`crates/xmpp` must produce them; see the room-info inventory in docs/04-protocol-reference.md).

## 7. Metadata fields written by doSetRoomMetadata (463-495)

`lobbyEnabled`, `visitorsLive`, `moderators` (list), `participants` (nullable list — null means open room), `visitorsEnabled` and `participantsSoftLimit` (config-form values kept unless metadata overrides), `startMutedChanged` event, `transcription`, `translation`, `recordingParams`, `asyncTranscription`, `transcribingEnabledChanged` (only when recording.isTranscribingEnabled AND asyncTranscription), `audioTranslationRequestsChanged` (map), `visitorTranslationLanguages` (comma-split, trim, drop empties; empty string clears). Each setter logs only real changes (204-233, 258-265).

## 8. Known concurrency caveat for the port

`SyncEventEmitter` fires listener callbacks on the queue thread (303). Two listeners (`JitsiMeetConferenceImpl`, role manager) run sequentially; a slow listener delays presence processing for the room. The Rust port should keep the sequential contract (order matters for ownership election) but give handlers a bounded budget, and document the deviation if handlers become tasks.
