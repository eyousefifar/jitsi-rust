---
id: lib-jitsi-meet:modules/xmpp/ChatRoom.ts
repo: lib-jitsi-meet
path: modules/xmpp/ChatRoom.ts
lang: ts
loc: 2844
kind: source
priority: 0
target: client
subsystem: client.xmpp.muc
status: done
decision: adapt
risk: high
requirements: [R-xs-010, R-fc-002, R-cl-001, R-cl-003]
touchpoints: ["MUC presence (XEP-0045)", "muc#user extensions", "muc#admin item IQ", "muc#owner config form", "jitsi_participant_* presence", "conference-properties presence", "json-message (http://jitsi.org/jitmeet)", "mute iq (jitmeet/{audio,video,desktop})", "jitsi:client-requirements iq", "message-retract/correct/fasten", "XEP-0215 extdisco:2 credentials", "room-info form fields (muc#roominfo_*)"]
rust_crates: []
perf_items: 2
tests_to_port: []
fixtures_needed: ["muc/", "muc/join/", "muc/kick/", "muc/errors/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/Polls.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/BreakoutRooms.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/FileSharing.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeNotAvailablePacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/EtherpadPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeatureExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/FeaturesExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantRegionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/clientrequirements/MissingFeatureExtension.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_time_restricted.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_short_lived_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_end_conference.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua]]"
  - "[[lib-jitsi-meet:JitsiParticipant.ts]]"
  - "[[lib-jitsi-meet:modules/recording/RecordingManager.ts]]"
  - "[[lib-jitsi-meet:modules/util/AsyncQueue.ts]]"
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts]]"

  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.clientRequirements.spec.ts]]"
---
## Purpose

The MUC room client: it joins the room, owns the occupant roster, translates presence, message, and presence-error stanzas into XMPP events, and sends the room administration IQs (kick, affiliation, lock, members-only) and focus-directed mute IQs. It is also the composition root for the six room sub-components: Lobby, AVModeration, BreakoutRooms, FileSharing, Polls, RoomMetadata (modules/xmpp/ChatRoom.ts:394-401). Deep material lives in [ChatRoom-notes.md](ChatRoom-notes.md). Behavior reference for `crates/xmpp` (MUC semantics) and `crates/focus` (what the focus receives and must send).

## In the system

`MucConnectionPlugin.createRoom` constructs one `ChatRoom` per bare room jid and routes presence/message/error stanzas to it (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:73-80, 114-186). `JitsiConference._init` creates the room through it (lib-jitsi-meet:JitsiConference.ts:644-852) and consumes its events through `JitsiConferenceEventManager`. `SignalingLayerImpl` reads the cached presence trees for source-name and legacy media state (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:242, 268, 273). Invariants: presence state per tag is single-valued (`addOrReplaceInPresence`, ChatRoom.ts:2266-2281); the focus occupant is identified by `moderator.isFocusJid` and never produces `MUC_MEMBER_JOINED` (ChatRoom.ts:1002-1021); all focus-sent commands (mute, client-requirements) are validated against `focusMucJid` (2569, 2599).

## Behavior notes

1. Join is two-phase: `moderator.sendConferenceRequest` (conference IQ) must resolve before the initial MUC presence goes out, except with `disableFocus` (ChatRoom.ts:532-559; lib-jitsi-meet:modules/xmpp/moderator.js:301-310). Docs/03-control-plane.md#3 step 8 describes the server side.
2. Initial presence carries `<x xmlns='http://jabber.org/protocol/muc'/>`, optional `<password>`, `<billingid>` when a reservation URL is set, and `<flip_device>` for participant replacement; the client flushes the socket right after (ChatRoom.ts:565-611).
3. Self-presence establishes `joined` and the local role; status 110 plus a `<permissions>` element (jitmeet ns) delivers server-forced permissions as a name/value map (ChatRoom.ts:936-993).
4. The occupant roster is keyed by full MUC jid. New occupants fire `MUC_MEMBER_JOINED` with 12 fixed arguments; updates fire role/botType/status/features-change events only on real deltas (ChatRoom.ts:996-1096).
5. Every presence is cached as a JSON tree in `lastPresences` and later read for source-name signaling and legacy `audiomuted`/`videomuted`/`videoType` interop (ChatRoom.ts:868-871, 2373-2420).
6. Tags starting `jitsi_participant_` are batched per stanza and delivered through one registered callback keyed by participant resource (ChatRoom.ts:1184-1202, 1221-1223).
7. Focus-only presence children: `conference-properties` (key/value limit and topology properties), `bridgeNotAvailable` (fires `BRIDGE_DOWN` once), `etherpad` (ChatRoom.ts:1126-1146, 1179-1183).
8. `transcription-status` is honored only from a hidden-domain member advertising the transcriber feature; the transcriber leaving resets the status as "exited abruptly" (ChatRoom.ts:1147-1167, 1595-1604).
9. Unavailable presence handles destroy (`MUC_DESTROYED`), kick status 307 (`KICKED` with actor/reason), and self-presence status 110 (drop all members, `MUC_LEFT` unless kicked) (ChatRoom.ts:1500-1611).
10. Presence errors map to typed outcomes: `PASSWORD_REQUIRED`, room-creation restriction with up to 3 jittered re-join attempts (500 ms base, 1.5 factor, ChatRoom.ts:1899-1916), visitors errors, members-only with `<lobbyroom>`, max users, time limit, and a breakout-room `not-allowed` that routes back to the main room (ChatRoom.ts:1854-1986).
11. Messages: groupchat `body` or jitmeet-ns elements; XEP-0461 replies; XEP-0308 corrections; `urn:xmpp:message-retract:1` retractions; `urn:xmpp:reactions:0` with one emoji per element; `urn:xmpp:fasten:0` moderated retraction accepted only from the bare room jid (ChatRoom.ts:1232-1492, 1619-1795).
12. `json-message` payloads are emitted as `JSON_MESSAGE_RECEIVED` only when the stanza is not delayed (stamps from XEP-0203 or legacy `jabber:x:delay`) (ChatRoom.ts:1677-1694, 1715-1730).
13. Room administration: kick (`role='none'` by nick), `setAffiliation` (bare jid), `lockRoom` and `setMembersOnly` via `muc#owner` forms; members-only first grants `member` affiliation to present occupants in one IQ (ChatRoom.ts:1993-2045, 2056-2255).
14. `discoRoomInfo` reads the room-info form: `muc_passwordprotected` feature, `muc#roominfo_meetingId`, `muc#roominfo_created_timestamp`, `muc#roominfo_lobbyroom`, `muc#roominfo_isbreakout`, `muc#roominfo_breakout_main_room`, `muc#roominfo_visitorsEnabled`, `muc#roominfo_messageModerationEnabled`, and re-runs on presence status 104 (ChatRoom.ts:652-745, 1700-1701).
15. Focus-directed mute IQs (`http://jitsi.org/jitmeet/{audio,video,desktop}`) are sent to `focusMucJid`; inbound ones are accepted only from the focus and only with text `true` (ChatRoom.ts:2533-2558, 2566-2711).
16. `onClientRequirements` (ns `jitsi:client-requirements`) carries action `reject|warn` and `missing-feature` children; with `reject` the client stays in the room but gets no media session (ChatRoom.ts:78-90, 2596-2657).
17. `leave()` disposes all sub-components, sends unavailable presence, and waits at most 5 s for `MUC_LEFT`; `end()` refuses in breakout rooms and messages the end-conference component (ChatRoom.ts:2719-2784).
18. `getShortTermCredentials` requests XEP-0215 `urn:xmpp:extdisco:2` short-lived tokens from the domain and caches them until 10 s before expiry (ChatRoom.ts:2792-2839).

## Rust design

No port. This file defines the client-visible MUC behavior contract that `crates/xmpp` must implement (R-xs-010) and that `crates/focus` must live within (R-fc-002): presence fan-out rules of facts 3-8, the error vocabulary of fact 10, the admin IQ forms of fact 13, and the room-info form fields of fact 14. Wire elements map to docs/04-protocol-reference.md sections 3-4; the server counterparts are the jicofo ConferenceIqHandler record and the prosody MUC plugins (linked). For a Rust headless test client, mirror: `struct ChatRoom { members: HashMap<Jid, Member>, last_presences: HashMap<Jid, Vec<Node>>, pres_map: Vec<Node>, role: Option<Role>, focus: Option<Jid> }` with the delta-detection of facts 4-6 as pure functions over `Member`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the presence JSON tree lazily (per-tag access) instead of always converting the full stanza with recursive `packet2JSON` (ChatRoom.ts:868-871) | One traversal instead of a full-tree allocation per presence stanza; visible in 500-occupant join storms | low | Checklist item 1: most consumers read 2-3 tags; the tree is rebuilt for every presence from every occupant. Wire-invisible. Server-side parity lives in the prosody MUC record. |
| Batch `MUC_MEMBER_JOINED` consumers: the 12-argument event forces `JitsiConference.onMemberJoined` to re-derive member fields (ChatRoom.ts:1008-1021) | Removes duplicate field extraction on the JS thread | low | Checklist item 2: the member object already exists; passing it directly removes a copy and keeps one source of truth. |

Checklist (docs/10-performance-playbook.md#5): no locks, no syscalls, no media bytes here; the hot cost is per-presence allocation, worst during joins (fact 1 note). At 10x room size, server-side fan-out dominates, not this file.

## Tests and fixtures

Behavior reference, nothing ported. Upstream specs exist and pin the trickiest behavior: `ChatRoom.spec.ts` (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts, 1472 loc) and `ChatRoom.clientRequirements.spec.ts` (fact 16). Fixtures to build for `crates/xmpp` conformance, fixture set `muc/`: a full join presence sequence (self-presence with 110 and permissions, focus presence, member presence with `jitsi_participant_*`), a kick sequence (307 + 110), a destroy presence, and one presence-error per row of the notes table (`muc/errors/`), plus a room-info disco#info result (fact 14).

## Open questions

1. Exact `handleStropheError` semantics (log-only vs user-facing). Resolve with the StropheErrorHandler record.
2. Whether `conference-properties` has a closed key set on the focus side. Resolve with the jicofo `JitsiMeetConferenceImpl` record (exists) and `ConferenceIqHandler`.
3. The `billingid`/machine-id privacy contract with the reservations backend (fact 2). Resolve with the prosody `mod_reservation` record.
