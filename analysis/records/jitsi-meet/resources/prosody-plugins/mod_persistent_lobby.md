---
id: jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_persistent_lobby.lua
lang: lua
loc: 205
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.persistent-lobby
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-020]
touchpoints: ["create-persistent-lobby-room / create-lobby-room global events", "maybe-destroy-room global event", "MUC persistent flag"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/persistent-lobby/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_destroy.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
---
## Purpose

Lets a lobby room outlive an empty main room. Without it, Prosody deletes the empty main room after its grace period, which also deletes the lobby while people still wait in it (jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua:1-5). It loads on the main VirtualHost and requires the `main_muc` and `lobby_muc` component options (5-6, 16-28).

## In the system

The module depends on `mod_room_destroy.lua`, which turns unsuppressed `maybe-destroy-room` requests into real destruction (11; mod_room_destroy.lua:14). It fires `create-lobby-room`, which `mod_muc_lobby_rooms.lua:753` handles, and suppresses or triggers `maybe-destroy-room`. `mod_muc_wait_for_host.lua:96` fires `create-persistent-lobby-room` with `reason = 'waiting-for-host'`; `room._data.lobbyroom` and `lobby_room.main_room_jid` are set by `mod_muc_lobby_rooms.lua:279` and 278.

## Behavior notes

1. `create-persistent-lobby-room` handling re-fires the event as `create-lobby-room`, then marks `room._data.persist_lobby = true` and `room:set_persistent(true)` (jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua:172-181).
2. The module registers handlers only after the target component and its `muc` module load, using `host-activated` and `module-loaded` events as waits (31-67).
3. On a main-room occupant leaving: health-check rooms, non-persistent rooms, and destroying rooms skip (110-117). When the main room is then empty, the module triggers destroy if the lobby is disabled (`lobbyroom` nil, for example disabled manually by a moderator) or if the lobby room exists and is empty (121-135). The destroy fires `maybe-destroy-room` with reason `main room and lobby now empty` and this module as caller (90-96).
4. On a lobby occupant leaving: lobbies without `main_room_jid` skip; the main room is resolved by JID and health-check or non-persistent rooms skip. When both the lobby and the main room are empty, the module triggers the main-room destroy (147-167).
5. `maybe-destroy-room` requests from any other caller are suppressed when the room has a persistent lobby whose lobby room still has occupants, by returning true (184-203). Requests from this module itself pass through (189-192). Main-room destruction cascades to lobby-room destruction inside `mod_muc_lobby_rooms` (125, 162).

## Rust design

Port as room-lifecycle policy in the `xmpp` crate (R-xs-010, R-xs-020). Types: `RoomLifecycleGuard { persist_lobby: bool }` on room state, and a `RoomDestroyRequest { room, reason, caller }` message that a central lifecycle arbiter evaluates. The arbiter runs the registered veto checks in order; this module's veto is "persistent lobby occupied". Its own destroy requests carry `caller: PersistentLobby` and bypass vetoes, matching fact 5. The two occupant-left hooks become one `on_occupant_left(room)` evaluation shared by the main and lobby services. Component-load ordering (fact 2) disappears: the Rust services start in dependency order.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the module runs one hook per occupant-leave with at most two room lookups and an occupant-count read (facts 3-4). Leaves are low-frequency relative to messages, and the destroy path is once per room lifetime.

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Port with fixtures as the gate, under `muc/persistent-lobby/`: a lobby occupied while the main room empties (destroy suppressed), both empty (destroy fires and cascades), a manually disabled lobby on main-room empty, and a third-party destroy request against an occupied persistent lobby.

## Open questions

1. Which production flows create persistent lobbies besides the wait-for-host gate of the mod_muc_wait_for_host record. Resolve by grepping the visitors component and external plugins for `create-persistent-lobby-room`. blocked: persistent-lobby creation flows — grep the visitors component (in corpus) + external plugins at the port
2. The exact grace-period behavior that makes the empty main room vanish without this module. Resolve from Prosody MUC persistent-room semantics when the lifecycle port lands. blocked: grace-period semantics — Prosody MUC persistent-room behavior, cite the core at the lifecycle port
