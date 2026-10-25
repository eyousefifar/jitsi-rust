---
id: jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_meeting_id.lua
lang: lua
loc: 339
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.meeting-id
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-025]
touchpoints: ["muc#roominfo_meetingId disco form field", "MUC presence status 307", "muc#admin IQ set", "jitsi_participant_region presence child", "json-message (http://jitsi.org/jitmeet)"]
rust_crates: [tokio, uuid, serde_json, quick-xml]
perf_items: 2
tests_to_port: ["tests/prosody/mod_muc_meeting_id_spec.js"]
fixtures_needed: ["muc/meeting-id/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_census.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_limit_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_resource_validate.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

MUC component module with four jobs. It assigns a UUID `meetingId` to each room and exposes it in disco and config forms. It gates non-focus joins behind jicofo with a bounded pre-join queue. It stamps the proxy-region header into occupant presence. It decodes body-less `json-message` groupchat payloads once and re-fires them as typed events (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:29-37).

## In the system

The module depends on `jitsi_permissions` and `jitsi_session` (mod_muc_meeting_id.lua:26-27). `mod_jitsi_session.lua:63` fills `session.user_region` from the proxy header that `process_region` reads (fact 6). Helpers come from `util.lib.lua`: `is_focus` (util.lib.lua:386), `is_focus_jid` (407), `presence_check_status` (512), `is_transcriber` (598). The client reads `muc#roominfo_meetingId` from the disco#info result in `lib-jitsi-meet:modules/xmpp/ChatRoom.ts:670`, and handles `jitsi_participant_region` in presence at ChatRoom.ts:907. `mod_fmuc.lua:711` also hooks `jicofo-unlock-room` and fires it at 879 when the main room joins over FMUC. `mod_visitors_component.lua:647` consumes `jitsi-endpoint-message-received`. `mod_visitors.lua:431` fires `jitsi-visitor-groupchat-pre-route`; `mod_filter_messages.lua:141` hooks it too.

## Behavior notes

1. `muc-room-pre-create` at priority 100 blocks non-focus clients from creating health-check rooms with `service-unavailable`. The priority runs before `mod_token_verification` (99) so the health-check error wins (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:39-52).
2. `muc-room-created` assigns `room._data.meetingId = uuid_gen()` and skips health-check rooms (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:55-66).
3. The field `muc#roominfo_meetingId` (text-single) is appended to every `muc-disco#info` form and to the `muc-config-form` result at priority 87 (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:69-86).
4. `muc-config-submitted` for `muc#roomconfig_moderatedroom` and `muc#roomconfig_presencebroadcast` returns true at priority 99, so clients cannot change these visitor-relevant options (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:89-94). `muc#roominfo_meetingId` submits apply only when the actor is admin; jicofo may overwrite the meeting ID (95-103).
5. On `muc-broadcast-presence` carrying status 307 (kick), the module resets the kicked occupant's affiliation to `none` (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:104-110).
6. `process_region` adds `jitsi_participant_region` with `session.user_region` to occupant pre-join presence, unless the presence already carries a region, the actor is admin, or the room is a health-check room (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:112-123, 127-134).
7. Health-check rooms admit only focus occupants; other joins get `service-unavailable` (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:136-144).
8. Jicofo lock: while `room._data.jicofo_lock` is not `false`, a non-focus pre-join sets the lock, pushes the event into `room.pre_join_queue` (bound 500), and returns true to stop the join. A focus pre-join fires `jicofo-unlock-room`. The hook runs at priority 8, just after the rate limit (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:146-168).
9. Unlock clears the lock, replays every queued presence through `room:handle_normal_presence`, skips events whose connection closed while queued, and drops the queue (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:170-189). A queue push failure logs an error and stops the join (159-162).
10. `filter_admin_set` at priority 10 on `iq-set/bare|host ...muc#admin:query` rejects any item that targets the focus by nick or by jid with `not-allowed`. It checks both attributes independently so a decoy nick cannot hide a focus jid (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:196-229). Tests confirm the rejection path in `mod_muc_lobby_rooms_spec.js:427`.
11. `muc-occupant-groupchat` at priority 45 removes `nick` children (namespace `http://jabber.org/protocol/nick`) from groupchat messages to block display-name forgery. It runs after Prosody's own prio-50 check (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:233-235).
12. `filterTranscriptionResult` hooks `message/bare` and `jitsi-visitor-groupchat-pre-route` (338-339). It processes only body-less groupchat messages, decodes `json-message` (namespace `http://jitsi.org/jitmeet` or none), and drops the stanza on JSON decode error (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:237-277).
13. A `transcription-result` payload from a non-transcriber is dropped (`is_transcriber`, util.lib.lua:598). Interim results forward without an event. Final transcripts require `transcript[1].text` non-empty and `participant.id`; the module enriches them with the occupant jid, `meetingId` as `session_id`, `fqn` from `extract_subdomain`, and `customer_id`, then fires `jitsi-transcript-received` (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:279-328).
14. Every other decoded endpoint message fires `jitsi-endpoint-message-received` with room, occupant, origin, stanza, and raw JSON text (jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua:332-335). No in-tree consumer of `jitsi-transcript-received` exists; it is an extension point for an external transcription service (unverified beyond the grep over reference clones).

## Rust design

Port as part of the `xmpp` crate MUC room service (R-xs-010, R-xs-011). Room extension state becomes `RoomData { meeting_id: Uuid, jicofo_lock: bool }` on the room object. The pre-join gate becomes a per-room `JoinGate` with a bounded `tokio::sync::mpsc` channel (bound 500) and one replay task; focus join sends `Unlock` and the task drains pending joins through the normal presence path, checking connection liveness first (facts 8-9). This replaces the synchronous replay loop and keeps backpressure explicit.

The focus-protection filter (fact 10) becomes a pre-router check on `muc#admin` IQ sets: reject with `cancel/not-allowed` when any item nick or jid resolves to the focus. The nick strip (fact 11) is one pass over message children in the groupchat pipeline.

Endpoint-message decoding (facts 12-14) becomes a typed `EndpointMessage` enum parsed once at route time, fanning out over an internal event channel. Keep the two JSON namespace variants and the drop-on-error rule. The transcript enrichment (fact 13) moves into a `TranscriptService` that owns `fqn` and `customer_id` derivation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replay queued joins in one spawned task after unlock, not inline in the focus presence handler | Removes the O(N) synchronous burst from the focus join latency; join storm of 500 (docs/10 gate M5) replays without blocking the focus stanza | low | Checklist (docs/10-performance-playbook.md#5) item 3: the unlock path runs N full presence handlers per item in the actor thread. A task per room moves this off the hot path |
| Typed one-pass decode for the known `json-message` message set, skipping `serde_json` for non-endpoint payloads | Moderate; one allocation instead of a decode table per body-less groupchat message | medium | Checklist items 1-2: every body-less groupchat message pays a JSON decode (fact 12). At 100+ endpoints the endpoint-message stream dominates MUC message CPU. Keep the exact drop rules of facts 12-13 |

## Tests and fixtures

Port `tests/prosody/mod_muc_meeting_id_spec.js` (jitsi-meet:tests/prosody/mod_muc_meeting_id_spec.js). It drives a real Prosody and covers the lock queue, unlock replay, and health-check rules. Fixtures under `muc/meeting-id/`: a create-then-focus-join-then-client-join presence sequence, the disco#info form with `muc#roominfo_meetingId`, a muc#admin IQ targeting focus (rejection), and a body-less `json-message` transcription-result.

## Open questions

1. Which service consumes `jitsi-transcript-received` in production. Resolve by checking external transcription plugin deployments or docker-jitsi-meet env wiring. blocked: jitsi-transcript-received production consumer — external transcription plugins (missing clones); resolve at deployment survey
2. Whether the 500-cap queue overflow path (fact 9 push failure) needs a specific error stanza for wire parity; the upstream log says error and stops the join. Resolve against `mod_muc_meeting_id_spec.js` expectations during the port. blocked: 500-cap overflow error stanza — resolve against mod_muc_meeting_id_spec.js expectations at the port (spec in corpus)
