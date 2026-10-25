---
id: jitsi-meet:resources/prosody-plugins/mod_muc_flip.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_flip.lua
lang: lua
loc: 195
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.deviceswitch
status: done
decision: port
risk: medium
requirements: [R-xs-010]
touchpoints: ["flip_device presence element", "MUC presence join", "muc-broadcast-presence", "context.user.id and features.flip JWT claims"]
rust_crates: []
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_flip_spec.js"]
fixtures_needed: ["muc/flip/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua]]"
---
## Purpose

Moves one JWT identity from one device to another inside the same room. A join presence carrying `<flip_device/>` from a session whose token `context.user.id` matches an existing occupant kicks the old occupant, transfers its role and affiliation, bypasses lobby and password gates, and silences the kicked device's presence notifications (jitsi-meet:resources/prosody-plugins/mod_muc_flip.lua:1-4, 46-49).

## In the system

It loads on the main MUC component and reaches the lobby MUC service through `process_host_module` on `lobby.<base>` (mod_muc_flip.lua:17, 173-195). The kick uses the same `room:set_role(nick, 'none')` path as `mod_muc_kick_participant`. The lobby bypass writes a `member` affiliation that the lobby pre-join gate accepts (mod_muc_flip.lua:66-73; mod_muc_lobby_rooms.lua:610-619). Helpers from util.lib.lua: 378 (`is_healthcheck_room`), 769 (`is_admin`), 644 (`process_host_module`).

## Behavior notes

1. On `muc-occupant-pre-join` the module finds the first occupant whose session token `context.user.id` equals the joiner's id (mod_muc_flip.lua:23-33, 50-60).
2. A valid flip requires the `<flip_device/>` tag, a matching id, and the `flip` feature true in the token (mod_muc_flip.lua:61-64).
3. On a valid flip it records `kicked_participant_nick` and `flip_participant_nick` in room `_data`, grants the joiner `member` affiliation when it had none, member or none, and saves the occupant with role `participant` (mod_muc_flip.lua:63-73).
4. When the room has a password, the module injects the room password into the join `<x/>` so the flip device bypasses the prompt (mod_muc_flip.lua:75-94).
5. A `flip_device` tag without the token feature, without a matching second device, or from a guest user is stripped so it cannot be abused (mod_muc_flip.lua:95-111).
6. On `muc-occupant-joined` (priority -2) the flip joiner copies the kicked occupant's affiliation; owner maps to role `moderator`, member to `participant`, and the kicked occupant is removed with `set_role(nick, 'none')` (mod_muc_flip.lua:117-145).
7. The same handler kicks the kicked user's node JID from the lobby room when the main room has one (mod_muc_flip.lua:146-157).
8. State clears after the transfer, and a `flip_device` tag is added to the kicked occupant's unavailable presence so clients suppress the leave notification (mod_muc_flip.lua:158-171).
9. The lobby MUC handle is captured when the lobby component loads, with a `module-loaded` fallback wait (mod_muc_flip.lua:180-195).

## Rust design

Port as a flip stage in the `xmpp` crate MUC room task keyed by `context.user.id`. State: `FlipState { kicked_nick: Nick, flip_nick: Nick }` on the room, applied in the pre-join gate and consumed at join. The lobby kick reuses the lobby room handle registry. Keep the `flip_device` tag on the kicked unavailable presence; clients use it to silence notifications (fact 8).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the id match walks occupants and their sessions once per flip-tagged join (fact 1); flips are rare user actions, not steady-state traffic.

## Tests and fixtures

Port `tests/prosody/mod_muc_flip_spec.js` (jitsi-meet:tests/prosody/mod_muc_flip_spec.js). Fixtures in `muc/flip/`: a valid flip join with password room, an abused tag strip, and the kicked device's unavailable presence carrying the tag.

## Open questions

1. Does the web client send `<flip_device/>` today, or is this only for mobile SDK joins. Resolve by grepping lib-jitsi-meet and the RN SDK. blocked: flip_device sender survey (lib-jitsi-meet + RN SDK grep) — resolve at the client workstream
