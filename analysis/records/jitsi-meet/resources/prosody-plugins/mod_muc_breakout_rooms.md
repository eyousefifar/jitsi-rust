---
id: jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_breakout_rooms.lua
lang: lua
loc: 813
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.breakout-rooms
status: done
decision: port
risk: high
requirements: [R-xs-010, R-xs-011, R-xs-021]
touchpoints: ["breakout_rooms message element", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=breakout_rooms", "muc#roominfo_isbreakout", "muc#roominfo_breakout_main_room", "muc#roominfo_lobbyroom", "maybe-destroy-room event", "jitsi-pre-session-unbind event"]
rust_crates: [tokio, serde_json, uuid, tracing]
perf_items: 2
tests_to_port: ["tests/prosody/mod_muc_breakout_rooms_spec.js"]
fixtures_needed: ["muc/breakout/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jiconop.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/BreakoutRooms.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Server logic for breakout rooms. It lives on the main VirtualHost, manages a dedicated `breakout.` MUC component, creates, renames, and removes breakout rooms on moderator commands, broadcasts room lists as `json-message` updates, moves participants between rooms, and derives breakout affiliations and lobby state from the main room (jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua:1-18, 210-290).

## In the system

The client half is `lib-jitsi-meet:modules/xmpp/BreakoutRooms.js`, which sends the four commands and consumes the `update` broadcasts (see that record; chat room wiring at ChatRoom.ts:320, 398). The module hooks two hosts at once: the main MUC (`main_muc` option) and the breakout MUC (`breakout_rooms_muc` option, default `breakout.<vhost>`), each resolved with a wait for the muc module (mod_muc_breakout_rooms.lua:57-67, 740-813). `mod_muc_cleanup_backend_services` reads the `breakout_rooms_active` flag this module sets (mod_muc_breakout_rooms.lua:226). The `jitsi-pre-session-unbind` global event it consumes is fired by the JWT auth module (mod_auth_token record, fact 8; mod_muc_breakout_rooms.lua:759-774). Disco metadata `muc#roominfo_isbreakout` and `muc#roominfo_breakout_main_room` reach the client through ChatRoom disco handling (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:697-708, cited in the BreakoutRooms record).

## Behavior notes

1. Commands are `<message><breakout_rooms type='...'/></message>` with type one of `features/breakout-rooms/add`, `remove`, `rename`, `move-to-room`; the sender must be an occupant with role `moderator` of the room named by the session query fields (mod_muc_breakout_rooms.lua:294-334, 51-55).
2. `add` creates a uuid-named room jid, bumps `breakout_rooms_counter`, stores the subject in `main_room._data.breakout_rooms`, sets `breakout_rooms_active`, forces the main room persistent, and broadcasts (mod_muc_breakout_rooms.lua:210-233).
3. Creation requests from clients are validated in `muc-room-pre-create`: only jids listed in the main room's map are allowed; invalid ones get `cancel/item-not-found` and are destroyed (mod_muc_breakout_rooms.lua:374-397).
4. `rename` updates the stored subject and calls `set_subject` on the live room; `remove` destroys the live room with the main room as alternate venue and drops the map entry (mod_muc_breakout_rooms.lua:235-290).
5. Updates broadcast one JSON `{type: 'breakout_rooms', event: 'features/breakout-rooms/update', roomCounter, rooms}` to every occupant of the main room and all breakout rooms, excluding admin/focus occupants (mod_muc_breakout_rooms.lua:130-205). Per room the payload has `id`, `jid`, `name` (subject), `participants` (jid, role, displayName, without focus), and the main room adds `isMainRoom` (mod_muc_breakout_rooms.lua:108-128, 149-174).
6. Broadcasts are rate limited to one per 0.3 seconds per main room through a timer guard (mod_muc_breakout_rooms.lua:48, 130-138).
7. `move-to-room` validates the target is a known breakout room or the main room itself, then sends the participant a personal `move-to-room` json-message; the client performs the actual leave and join (mod_muc_breakout_rooms.lua:344-367).
8. Room switching is guarded by `switching_room_cache` (1000 entries): a leave with status text `switch_room` records `main_room_jid/resource = bare jid` on the breakout host and `occupant.nick` on the main host; a join to the same key from a different bare jid gets `cancel/conflict`, and the state clears on join or unbind (mod_muc_breakout_rooms.lua:72-74, 458-471, 551-561, 573-632, 758-774, 786-793).
9. A session may only enter a breakout room if it previously joined the main room: `origin.jitsi_breakout_main_jid` must equal the main room jid, else `cancel/not-allowed` (mod_muc_breakout_rooms.lua:424-428, 610-614).
10. Joins are checked for nick collisions across the main room and every sibling breakout room, answered with `cancel/conflict` (mod_muc_breakout_rooms.lua:563-569, 598-631).
11. Affiliations in breakout rooms delegate to the main room through a `room_mt.get_affiliation` override; a missing main room maps to `none` (mod_muc_breakout_rooms.lua:722-737).
12. `get_members_only` also delegates to the main room, so lobby members-only state covers breakout rooms (mod_muc_breakout_rooms.lua:708-719).
13. Room disco adds `muc#roominfo_isbreakout = true` and `muc#roominfo_breakout_main_room`; when the main room has an active lobby, the breakout room inherits `muc#roominfo_lobbyroom` (mod_muc_breakout_rooms.lua:662-706).
14. When the last non-focus occupant leaves all rooms, a 5-second timer fires `maybe-destroy-room` with reason `All occupants left.`; the global handler suppresses destruction from other callers while any breakout room has occupants (mod_muc_breakout_rooms.lua:49-50, 486-527).
15. Destroying the main room destroys every breakout room with the same reason (mod_muc_breakout_rooms.lua:530-540).
16. Every occupant join or leave in an active breakout set triggers a rate-limited broadcast, and joining cancels a pending close timer (mod_muc_breakout_rooms.lua:399-429, 473-488).
17. The module fires `jitsi-breakout-occupant-leaving` before processing a leave, an extension point consumed out of tree (`unverified` in-tree consumer) (mod_muc_breakout_rooms.lua:458-465). — blocker: needs live observation or the referenced external source
18. `on_message` resolves rooms with the global `get_room_by_name_and_subdomain`, which the import block does not bind; resolution depends on Prosody's shared plugin environment (`unverified`) (mod_muc_breakout_rooms.lua:37-42, 313). — blocker: needs live observation or the referenced external source

## Rust design

Port as a `BreakoutCoordinator` service in the `xmpp` crate owning the breakout MUC host (R-xs-021). Types: `BreakoutGroup { id: Uuid, subject: String, room: RoomHandle }`, `BreakoutSet { groups: Vec<BreakoutGroup>, counter: u64, active: bool }` stored on the main room. The coordinator subscribes to main-room occupant events and answers moderator commands from a component message router, with the same JSON payloads (facts 1, 5) and the 0.3 s broadcast coalescer as a `tokio::time` debounce (fact 6).

The switching cache becomes `HashMap<RoomKey, BareJid>` with entries keyed by `(main_room, resource)` and TTL by unbind; conflict checks run in the room admission path (facts 8-10). Affiliation and members-only delegation (facts 11-12) disappear as code: both room hosts resolve affiliations through the same `RoomRegistry`, which is the design correction upstream approximates with `room_mt` overrides. Room destroy flows keep the `maybe-destroy` veto and TTL semantics so auto-close parity holds (facts 14-15).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One coalesced update per 300 ms window is kept, but computed once over a room-set snapshot shared by broadcast | Removes per-occupant JSON rebuild; one encode serves all recipients | low | Checklist (docs/10-performance-playbook.md#5) item 1: upstream encodes one JSON message per broadcast (fact 5) and re-sends the same string to each occupant; keep that but build the room snapshot once. At a 16-room breakouts broadcast this is already upstream behavior; the port must not regress it |
| Replace the per-join sibling-room scan (fact 10) with an index from bare jid to occupied rooms | Removes N-rooms map lookups per join in large breakout sets | low | Checklist item 5: with 16 breakout rooms each join walks all rooms (facts 9-10). An index `occupied_rooms[bare_jid] -> {room}` makes it O(1). Gate: join latency with 16 rooms before and after |

## Tests and fixtures

Port `tests/prosody/mod_muc_breakout_rooms_spec.js` (jitsi-meet:tests/prosody/mod_muc_breakout_rooms_spec.js, 373 lines). It covers add, remove, rename, move-to-room, auto-close, and metadata. Fixtures in `muc/breakout/`: an add command plus update broadcast, a move-to-room request, a conflict join error, an auto-close destroy, and the breakout disco#info form.

## Open questions

1. The global resolution of `get_room_by_name_and_subdomain` in fact 18; if Prosody does not share environments, this line would error on first command. Resolve by running the upstream spec with a stock Prosody and watching for the nil-call, then mirror the working semantics explicitly. blocked: global get_room_by_name_and_subdomain resolution — run the upstream spec against stock Prosody at the MUC port (spec exists in the corpus)
2. Whether clients rely on receiving their own `move-to-room` message only, or also on the follow-up update broadcast ordering (facts 5, 7). Resolve by replaying the upstream spec capture to a stock client. blocked: client move-to-room ordering — replay the upstream spec capture to a stock client (M2 replay)
3. Which component consumes `jitsi-breakout-occupant-leaving` (fact 17). Resolve by grepping jitsi-meet-prosody-provisioning and visitor plugins. blocked: jitsi-breakout-occupant-leaving consumer — grep jitsi-meet-prosody-provisioning (external repo, missing clone)
