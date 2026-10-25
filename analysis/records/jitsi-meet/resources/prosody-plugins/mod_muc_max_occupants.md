---
id: jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_max_occupants.lua
lang: lua
loc: 72
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.policy
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-024]
touchpoints: ["MUC presence", "muc_max_occupants config"]
rust_crates: []
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_max_occupants_spec.js"]
fixtures_needed: ["muc/policy/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Caps the number of participants per MUC room with `muc_max_occupants`. JIDs and domains in `muc_access_whitelist` join without consuming slots; gateway and recorder JIDs use this (jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua:1-6, 12-13).

## In the system

It loads under the MUC component and hooks `muc-occupant-pre-join` at priority 10, before most join logic (mod_muc_max_occupants.lua:70-72). Healthcheck rooms are exempt through `util.is_healthcheck_room` (mod_muc_max_occupants.lua:10, 23-25; util.lib.lua:378). Lobby joins go through the same pre-join chain, so the cap applies there too (unverified; the lobby plugin does not bypass it).

## Behavior notes

1. With no whitelist the module rejects a join when `room._occupants` count already reaches the global cap, replying `cancel/service-unavailable` (mod_muc_max_occupants.lua:44-49).
2. With a whitelist it counts only non-whitelisted occupants and rejects when the free slot count drops to zero or below, same error (mod_muc_max_occupants.lua:52-66).
3. A per-room `muc_max_occupants` room config value overrides the global cap (mod_muc_max_occupants.lua:38, 42).
4. Whitelist matching accepts the sender domain or the bare JID (mod_muc_max_occupants.lua:33-35).
5. The check runs only for a `from` that has no room nick yet, so re-joins with an existing nick skip the cap (mod_muc_max_occupants.lua:37).
6. Senders without a user part (component JIDs) pass through (mod_muc_max_occupants.lua:27-30).
7. The module registers the hook only when the global cap is above zero (mod_muc_max_occupants.lua:70-72).

## Rust design

A join gate in the `xmpp` crate MUC service before occupant insertion. State: `RoomCapacity { global: i64, per_room_override: Option<i64>, whitelist: HashSet<JidDomain|BareJid> }`. The port counts occupants once (it already keeps a roster) and answers `service-unavailable` on exhaustion. Fix the upstream ambiguity for concurrent joins by serializing join admission per room in the room task (fact upstream flags a race at mod_muc_max_occupants.lua:51).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one roster count plus one pass over occupants per join attempt. The Rust port drops the second pass because the whitelist count is maintained incrementally; that is a design correction, not a speedup.

## Tests and fixtures

Port `tests/prosody/mod_muc_max_occupants_spec.js` (jitsi-meet:tests/prosody/mod_muc_max_occupants_spec.js). Fixtures in `muc/policy/`: a full-room join rejection and a whitelisted recorder join past the cap.

## Open questions

1. Whether a per-room `max_occupants` config form exists that clients can set. Resolve by grepping room config form code for `max_occupants`. resolved: no per-room config form exists (grep over room-config form code = 0); the limit is host/module config only (mod_muc_max_occupants.lua:2)
