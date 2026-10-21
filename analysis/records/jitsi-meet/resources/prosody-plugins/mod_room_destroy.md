---
id: jitsi-meet:resources/prosody-plugins/mod_room_destroy.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_room_destroy.lua
lang: lua
loc: 15
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.room-destroy
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-011]
touchpoints: ["maybe-destroy-room global event", "MUC room destroy"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/room-destroy/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
---

## Purpose

Turns a `maybe-destroy-room` request into an actual MUC room destruction, in a way other lifecycle modules can suppress first. It is the execution end of the room-destroy negotiation that `mod_persistent_lobby` starts (jitsi-meet:resources/prosody-plugins/mod_room_destroy.lua:1-2).

## In the system

The global hook registers at priority -1, so every default-priority handler runs before it; a handler that returns true, such as the occupied-lobby veto in `mod_persistent_lobby.lua:185-203`, stops the destroy. `mod_persistent_lobby.lua:11` depends on this module. Requests arrive from `mod_persistent_lobby.lua:90-96` with the requesting module name as `caller`.

## Behavior notes

1. The handler logs `Destroying room <jid> (requested by <caller>)`, clears the room's persistent flag, and calls `room:destroy(nil, reason)` with the request's reason (jitsi-meet:resources/prosody-plugins/mod_room_destroy.lua:4-12).
2. Room destruction cascades to the attached lobby room through `mod_muc_lobby_rooms` (mod_persistent_lobby.lua:125, 162).

## Rust design

Port as one branch of the `xmpp` crate room-lifecycle arbiter (R-xs-010, R-xs-011): after all veto checks pass, `arbiter.destroy(RoomDestroyRequest { room, reason, caller })` clears persistence and destroys the room. The two-line handler carries no state of its own; the design content lives in the event contract, which the persistent-lobby record owns.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the handler runs once per room destroy, a once-per-room-lifetime event; a destroy fans out presence to occupants, whose cost belongs to the MUC destroy path, not here.

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Cover it through the persistent-lobby fixtures of `muc/persistent-lobby/` plus one `muc/room-destroy/` fixture: an unsuppressed `maybe-destroy-room` that produces the destroy and its cascade.

## Open questions

none.
