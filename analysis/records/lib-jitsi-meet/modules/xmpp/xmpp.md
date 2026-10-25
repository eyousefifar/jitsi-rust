---
id: lib-jitsi-meet:modules/xmpp/xmpp.ts
repo: lib-jitsi-meet
path: modules/xmpp/xmpp.ts
lang: ts
loc: 1431
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: high
requirements: [R-cl-001, R-cl-002, R-cl-003, R-xs-002, R-xs-004, R-xs-005, R-xs-023]
touchpoints: ["disco#info component identities", "XEP-0115 entity capabilities", "jiconop push at bind", "json-message@http://jitsi.org/jitmeet", "XEP-0215 extdisco", "speakerstats message@http://jitsi.org/jitmeet"]
rust_crates: [nitro-modules]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/BreakoutRooms.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/FileSharing.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.ping.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.rayo.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.logger.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.util.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.disco.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/Caps.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_end_conference.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jiconop.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[jitsi-meet:config.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.spec.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConnectionEvents.ts]]"
---
## Purpose

`XMPP` is the lib-jitsi-meet connection facade. It owns connection setup and status classification, JWT token handling, feature discovery of server components via domain disco#info, the client's advertised capability list, room creation and JID rules, and the private-message routing for the jitsi-meet plugin components (lib-jitsi-meet:modules/xmpp/xmpp.ts:267-297, 315-437).

This is a behavior reference, not a port target (analysis/ANCHOR.md). It defines what `crates/xmpp` must advertise and emit so a stock client works. Deep tables live in [xmpp-notes.md](xmpp-notes.md).

## In the system

`JitsiConnection` wraps exactly one `XMPP` (lib-jitsi-meet:JitsiConnection.ts; unverified line). The constructor builds the `XmppConnection` (xmpp.ts:347-355), the `Moderator` (xmpp.ts:357), the emuc/jingle/rayo plugins (xmpp.ts:893-917), and `Caps` with clientNode `https://jitsi.org/jitsi-meet` (xmpp.ts:405). `JitsiConference` consumes `createRoom`, the events, and `moderator` (lib-jitsi-meet:JitsiConference.ts:425-432). Component addresses discovered here are used by the app-facing feature modules (breakout rooms, polls, speaker stats, av moderation, room metadata, file sharing, visitors). — blocker: needs live observation or the referenced external source

## Behavior notes

1. The JWT token is appended as a `token=` URL parameter on the service URL, never sent as a stanza credential (xmpp.ts:190-194); `refreshToken` rebuilds the URL and triggers an XEP-0198 resume with the new URL (xmpp.ts:1422-1429; XmppConnection.ts:879-909).
2. On `RESUMING`, the token is decoded and an expired `exp` cancels the scheduled resume and fires `CONNECTION_TOKEN_EXPIRED` (xmpp.ts:386-401).
3. Shard changes detected by the keep-alive header check become `CONNECTION_FAILED` — graceful (`SHARD_CHANGED_ERROR`) only under the testing flag, otherwise `OTHER_ERROR` with details `shard_changed`, `suspend_time` (ping gap), `time_since_last_success` (xmpp.ts:360-384, 925-959).
4. The client advertises its features through caps at startup: jingle, RTP/ICE/DTLS/SCTP, `json-encoded-sources`, RTX, opus-red, REMB, TCC (not Firefox < 115), rayo client, E2EE, `source-name`, `receive-multiple-video-streams`, `ssrc-rewriting-1`, `rtp-mid-demux`, `visitors-1`, `start-muted-room-metadata`, `client-requirements-1`, and optional `audio-translation` (xmpp.ts:461-532; full table in xmpp-notes.md section 1). jicofo and the bridge read these from presence caps to pick signaling modes.
5. On CONNECTED the client runs discovery once (`sendDiscoInfo` latch): XEP-0215 credentials (via the jingle plugin) and a domain disco#info through `caps.getFeaturesAndIdentities` (xmpp.ts:1006-1034). It errors loudly if the domain does not advertise `urn:xmpp:ping` (xmpp.ts:1019-1022).
6. Domain disco#info identities assign component addresses by identity type: `av_moderation`, `end_conference`, `audio-translation`, `speakerstats`, `lobbyrooms` (sets `lobbySupported`), `shard`, `region`, `release`, `breakout_rooms`, file sharing, `room_metadata` (which disables further disco, TURN comes via metadata), `visitors`, `polls` (xmpp.ts:639-745; table in xmpp-notes.md section 2). This is the discovery contract for the `crates/xmpp` plugins [R-xs-023].
7. A jiconop-style push at bind is consumed from system `message` stanzas with `services`/`query` children and fed into the same identity processor; the handler deletes itself after one informative push (xmpp.ts:803-811, 828-842) [R-xs-005].
8. Private messages from known component JIDs carry `json-message` in `http://jitsi.org/jitmeet` with a `type` field routing to speaker stats, av moderation, breakout rooms, file sharing, room metadata, visitors, and polls events; messages arriving before discovery are buffered and replayed (xmpp.ts:542-576, 741-744; xmpp-notes.md section 4).
9. Connection failures are classified by Strophe status and last error: `x-strophe-bad-non-anon-jid` -> `PASSWORD_REQUIRED`, BOSH 5xx drop -> `SERVER_ERROR`, other drops -> `CONNECTION_DROPPED_ERROR`, AUTHFAIL -> `PASSWORD_REQUIRED` with the text parsed out of the SASL failure XML (xmpp.ts:1047-1123; classification table in xmpp-notes.md section 3).
10. `connect()` defaults the JID to `anonymousdomain || domain` and forces the authenticated domain when the URL has `login=true` or a token is present (xmpp.ts:1155-1185) [R-xs-002].
11. `createRoom` builds `room@muc/<nickname>` with a random 8-char lowercase hex nickname or an app callback (xmpp.ts:1197-1211); the muc domain is lowercased (xmpp.ts:1220-1222).
12. Unload handling registers `beforeunload` and `pagehide` (Chrome 154 dropped default unload); on BOSH it switches to synchronous sending and prefers `sendUnavailableBeacon` so no ghost occupant remains until the XEP-0198 session times out; on WebSocket it just disconnects and flushes (xmpp.ts:417-437, 853-888).
13. `disconnect()` is idempotent via `_disconnectInProgress` and resolves immediately if `connect` was never called (the visitors-over-HTTP case) (xmpp.ts:1294-1323).
14. `sendDominantSpeakerEvent` and `sendFaceLandmarksEvent` send `<speakerstats>`/`<faceLandmarks>` messages to the speaker stats component with `room`, `silence`, and landmark attributes in `http://jitsi.org/jitmeet` (xmpp.ts:1331-1370).
15. `tryParseJSONAndVerify` unescapes HTML entities (jigasi compatibility) and requires a `type` field (xmpp.ts:1381-1416).

## Rust design

No port. Three consequences for the server crates:

1. `crates/xmpp` must implement the discovery surface of facts 4-8: domain disco#info identities per component (xmpp-notes.md section 2), caps `ver` handling, the bind-time push, and the private `json-message` routing [R-xs-004, R-xs-005, R-xs-023]. Prosody plugin parity is the acceptance bar (docs/03-control-plane.md#2).
2. `crates/xmpp` auth must reproduce the failure wire shapes of fact 9 (SASL `<failure><text>` text, guest-vhost CONNFAIL condition) because the app UI switches on them [R-xs-002].
3. Nitro boundary: protocol logic stays TypeScript [R-cl-003]; a native `xmpp-core` module moves bytes only [R-cl-001] with a JS fallback [R-cl-002] (docs/05-client-integration-rn.md#5.4, docs/10-performance-playbook.md#3 C1).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this file is control flow — one disco#info per connect, per-message JSON parse only for component messages; no per-packet work, no locks, no syscalls. At 10x scale (M5 gate: 10k clients, join storm 500/s) the recurring cost is discovery on every (re)connect.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the domain disco#info result across reconnects in the same page session (the `sendDiscoInfo` latch already skips re-query on resume, xmpp.ts:800-801, 1034); rely on the bind-time push (fact 7) for region/shard updates | Removes one IQ round trip per reconnect; cuts server disco load during reconnect storms | low | Checklist item 5: the component topology rarely changes mid-session and the push channel exists precisely to update it. Wire-invisible; keep exact first-connect behavior. Client-only (Nitro era), JS fallback [R-cl-002]. |

## Tests and fixtures

Upstream reference test: `modules/xmpp/xmpp.spec.ts` (verified: reference/lib-jitsi-meet/modules/xmpp/xmpp.spec.ts). Fixtures under `xmpp/` for `crates/xmpp` acceptance: a domain disco#info result carrying every identity type of xmpp-notes.md section 2; a jiconop push message; each component `json-message` type; an AUTHFAIL SASL failure with `<text>`; a `x-strophe-bad-non-anon-jid` CONNFAIL trace; a BOSH 5xx drop followed by `SERVER_ERROR` classification; a presence caps `ver` computed from the fact-4 feature list.

## Open questions

1. Which Prosody modules emit each identity type in fact 6 (`mod_...` per component) so `crates/xmpp` ports the exact identity categories/names. Resolve with the prosody-plugins records (`reference/jitsi-meet/resources/prosody-plugins/`).
2. The `room_metadata` identity disables XEP-0215 discovery in favor of metadata-delivered TURN info (xmpp.ts:722-727). The metadata TURN payload shape is owned by the room-metadata component record; confirm the client fallback when metadata never arrives. Resolve with the `RoomMetadata.ts` record.
3. `attach()` (xmpp.ts:1133-1148) exists for server-created connections (rid/sid BOSH attach); decide whether `crates/xmpp` needs to support BOSH attach or WebSocket-only makes it dead code. Resolve at the `crates/xmpp` transport decision point.
