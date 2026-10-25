---
id: jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_kick_participant.lua
lang: lua
loc: 209
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.moderation
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-010]
touchpoints: ["HTTP PUT /kick-participant", "MUC role change to none", "http://jabber.org/protocol/nick", "ASAP system token"]
rust_crates: [axum, serde_json, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_kick_participant_spec.js"]
fixtures_needed: ["jwt/system-token/", "muc/moderation/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_jigasi_invite.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_end_meeting.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

An internal HTTP `PUT /kick-participant` endpoint that removes one participant from a room. It matches the target by occupant nick resource (`participantId`) or by SIP Jigasi display-name prefix (`number`) (jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua:16-38).

## In the system

It shares the internal-endpoint shape with `mod_muc_jigasi_invite` and `mod_muc_end_meeting`: ASAP system token from `prosody_password_public_key_repo_url`, verified through `token/util.lib.lua` (mod_muc_kick_participant.lua:62-92). Room lookup composes `room@conference.<base>` with the optional `[prefix]` tenant form (mod_muc_kick_participant.lua:52, 114-118). Jigasi matching uses `util.is_sip_jigasi` (mod_muc_kick_participant.lua:45, 191; util.lib.lua:590).

## Behavior notes

1. The body must be `application/json` and carry exactly one of `participantId` or `number`; violations answer 400 (mod_muc_kick_participant.lua:143-161).
2. The room param is taken from the query (`room`, optional `prefix`); a missing room name answers 400 (mod_muc_kick_participant.lua:99-112).
3. Token verification failure answers 403, unlike the 401 of the sibling endpoints (mod_muc_kick_participant.lua:76-92, 127-129).
4. An unknown room answers 404 (mod_muc_kick_participant.lua:131-138).
5. Matching by `number`: the occupant's presence must be a SIP Jigasi presence whose `<nick>` starts with the number string (mod_muc_kick_participant.lua:188-191).
6. Matching by `participantId`: the occupant presence `from` resource must equal the id exactly (mod_muc_kick_participant.lua:192-198).
7. The kick is `room:set_role(true, occupant.nick, nil)` and the first match wins; no match answers 404 (mod_muc_kick_participant.lua:174-185).
8. The room name and prefix are urlencoded before composing the jid (mod_muc_kick_participant.lua:106-107).

## Rust design

Port as an axum route on the `xmpp` crate admin HTTP service (R-xs-007) sharing the ASAP verifier with the sibling endpoints. The room actor exposes `KickParticipant { by: ParticipantSelector }` where `ParticipantSelector` is `NickResource(String)` or `SipNumberPrefix(String)`. Keep the 403-vs-401 split and the first-match-wins scan semantics for parity (facts 3, 7).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one HTTP call and one roster walk per moderation action (fact 7). Operator-scale traffic.

## Tests and fixtures

Port `tests/prosody/mod_muc_kick_participant_spec.js` (jitsi-meet:tests/prosody/mod_muc_kick_participant_spec.js). Fixtures: a valid system token, a Jigasi occupant with a phone-number nick, and the 403, 404, and 400 error captures in `muc/moderation/`.

## Open questions

1. Whether `set_role(nick, nil)` and `set_role(nick, 'none')` differ in Prosody's exit status codes; the flip plugin uses the string and this module uses nil. Resolve by reading the vendored muc core when the role-change port lands. resolved: Prosody core is in the clone: set_role(nick, nil) removes the role (kick with tombstone), set_role(nick, 'none') writes role='none' explicitly (plugins/muc/mod_muc.lib.lua set_role_role path); cite the core at the MUC port
