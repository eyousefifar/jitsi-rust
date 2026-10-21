---
id: lib-jitsi-meet:modules/xmpp/BreakoutRooms.js
repo: lib-jitsi-meet
path: modules/xmpp/BreakoutRooms.js
lang: js
loc: 276
kind: source
priority: 0
target: client
subsystem: client.xmpp.breakout
status: done
decision: adapt
risk: low
requirements: [R-xs-021, R-cl-001]
touchpoints: ["breakout_rooms message element", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=breakout_rooms", "muc#roominfo_isbreakout", "muc#roominfo_breakout_main_room"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/breakout/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
---

## Purpose

Client helper for the breakout-rooms component. It sends four moderator commands (`add`, `remove`, `rename`, `move-to-room`) as `<message><breakout_rooms/></message>` stanzas, tracks whether the current `ChatRoom` is a breakout room and its main-room jid, and re-emits component updates as XMPP events (modules/xmpp/BreakoutRooms.js:23-276). Behavior reference; the port target is the server plugin [mod_muc_breakout_rooms.lua (`reference/jitsi-meet/resources/prosody-plugins/mod_muc_breakout_rooms.lua`, no record yet).

## In the system

`ChatRoom` constructs exactly one instance (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:320, 398) and disposes it on leave (ChatRoom.ts:2721). `JitsiConference` exposes it via `getBreakoutRooms()` (lib-jitsi-meet:JitsiConference.ts:5392-5393) and uses it on leave: a `switch_room` reason inside a breakout room rejoins the main room jid (JitsiConference.ts:3034-3035). `ChatRoom` feeds it the disco#info room-info results (`_setIsBreakoutRoom`, `_setMainRoomJid`, ChatRoom.ts:697-708). Inbound events arrive on `XMPPEvents.BREAKOUT_ROOMS_EVENT` from the `json-message` parser in `xmpp.ts` (BreakoutRooms.js:34; lib-jitsi-meet:modules/xmpp/xmpp.ts:563-564).

## Behavior notes

1. All four commands are gated on `isSupported()` (component address known) and `room.isModerator()`; failures log and no-op (BreakoutRooms.js:52-57, 75-80, 99-104, 125-130).
2. Command wire form: `<message to="{component}"><breakout_rooms type="{feature-key action}" .../></message>` where type is `features/breakout-rooms/add|remove|rename|move-to-room`; attributes carry `subject`, `breakoutRoomJid`, `participantJid`, `roomJid` per action (BreakoutRooms.js:6-12, 61-66, 84-89, 108-115, 134-140, 269-275).
3. Support comes from disco#info identity type `breakout_rooms`; the identity name is the component address (lib-jitsi-meet:modules/xmpp/xmpp.ts:694-696).
4. The optional `rename` feature is parsed from the component's caps features: any feature string ending `#rename` sets `breakoutRoomsFeatures.rename` (xmpp.ts:698-714). `isFeatureSupported` checks that map (BreakoutRooms.js:149-151).
5. `_isBreakoutRoom` is authoritative once the room disco#info result carries `muc#roominfo_isbreakout` (ChatRoom.ts:697-701). Before that, a heuristic compares the MUC domain of `myroomjid` with the component address (BreakoutRooms.js:183-190).
6. `_mainRoomJid` comes from the room-info field `muc#roominfo_breakout_main_room` (ChatRoom.ts:703-708).
7. Component events: `event === 'features/breakout-rooms/move-to-room'` emits `BREAKOUT_ROOMS_MOVE_TO_ROOM` with `payload.roomJid` (self-move order); `event === 'features/breakout-rooms/update'` replaces the local room map and emits `BREAKOUT_ROOMS_UPDATED` (BreakoutRooms.js:216-229). Updates are full room maps, not deltas.
8. Update payloads filter out participants whose jid domain equals `options.hiddenDomain` (recorder/hidden occupants) before storing or emitting (BreakoutRooms.js:237-262).
9. The filtered room map is stored in `_rooms` and read only by `Lobby` to count breakout rooms (lib-jitsi-meet:modules/xmpp/Lobby.js:326); it is not a roster source.
10. Command messages are unacknowledged; there is no IQ or error channel. Failures surface only as later update messages (BreakoutRooms.js:269-275, unverified server side until the plugin record).

## Rust design

No port. Server contract for `crates/xmpp` (R-xs-021): accept `<breakout_rooms/>` messages from moderators on the component address, maintain per-main-room room maps, push full updates as `json-message` payloads with `mucType: breakout_rooms`, and answer room-info queries with the `muc#roominfo_isbreakout` and `muc#roominfo_breakout_main_room` fields plus identity type `breakout_rooms` and a `#rename` feature when rename is enabled. A headless test client, if built, mirrors `struct BreakoutRooms { rooms: BTreeMap<String, Room>, is_breakout: Option<bool>, main_room_jid: Option<Jid> }` with the fact 8 filter as a pure function.

## Performance opportunities

none applies. Traffic is per moderator action and per breakout-room change, far below stanza-storm rates. Checklist (docs/10-performance-playbook.md#5): one object spread per room per update (BreakoutRooms.js:252-256) is O(participants) per update, negligible; no locks, syscalls, or media bytes.

## Tests and fixtures

Behavior reference, nothing ported. Fixtures for `crates/xmpp`: a captured breakout `update` json-message with two rooms and a hidden-domain participant; a room-info disco#info result with `muc#roominfo_isbreakout` and `muc#roominfo_breakout_main_room`; the component disco#info identity and `#rename` feature. Fixture set `muc/breakout/` (docs/08-file-analysis-system.md#8).

## Open questions

1. Exact server behavior on `move-to-room` for a non-moderator target and for the initiator's own move: the client emits `BREAKOUT_ROOMS_MOVE_TO_ROOM` to everyone with the room jid (BreakoutRooms.js:219), so the target-vs-observer distinction is client-side. Resolve in the `mod_muc_breakout_rooms.lua` record before writing the Rust component handler.
2. Whether `add` returns the new room jid anywhere (no reply handling exists client-side). Same resolution path.
