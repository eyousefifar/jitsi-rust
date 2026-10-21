---
id: jitsi-meet:resources/prosody-plugins/mod_time_restricted.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_time_restricted.lua
lang: lua
loc: 151
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-023]
touchpoints: ["json-message (http://jitsi.org/jitmeet)", "muc-room-created/destroyed", "muc-occupant-joined"]
rust_crates: [tokio, serde_json, quick-xml]
perf_items: 1
tests_to_port: ["tests/prosody/mod_time_restricted_spec.js"]
fixtures_needed: ["muc/time-restricted/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
---

## Purpose

Enforces a per-conference time limit on the main MUC component. Every room gets a destroy timer of `conference_max_minutes` (plus an optional grace period); on expiry the room is destroyed and its name is blocked from re-creation. Every occupant receives a `time_restricted` json-message with the limit and elapsed seconds so clients render a countdown (jitsi-meet:resources/prosody-plugins/mod_time_restricted.lua:1-21, 62-86).

## In the system

Loaded on the conference MUC component. The client surface is the `json-message` pipeline: `from = room.jid` makes lib-jitsi-meet route it through `ChatRoom.onMessage` and surface it as a non-participant message (mod_time_restricted.lua:80-84; lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1953 handles the time-limit state). Health-check rooms are excluded everywhere through `util.is_healthcheck_room` (mod_time_restricted.lua:23, 91, 98; util.lib.lua:377-380).

## Behavior notes

1. `conference_max_minutes` (default 5) sets the destroy timeout; `conference_grace_seconds` (default 0) delays the teardown past the visible countdown; `conference_blocked_cleanup_hours` (default 0) keeps a destroyed room name blocked until restart (mod_time_restricted.lua:3-18).
2. `muc-room-created` stamps `room.time_restricted_created` and arms a one-shot Prosody timer for DESTROY_AT (mod_time_restricted.lua:88-108).
3. The timer marks the room JID in `restricted_rooms` with the destruction time and destroys the room with a human-readable reason; a fractional limit is rendered with `%g` so the format call cannot crash (mod_time_restricted.lua:101-106).
4. `muc-room-pre-create` (priority 200) rejects re-creation of a blocked room JID with `cancel/resource-constraint` (mod_time_restricted.lua:131-143).
5. Blocked entries self-expire lazily in `is_blocked` when `BLOCKED_CLEANUP_SECONDS` elapses; with cleanup enabled a 300 s timer also sweeps the map so it does not grow unbounded (mod_time_restricted.lua:32-56).
6. On every occupant join the module sends the countdown json-message `{type:'time_restricted', durationSeconds, elapsedSeconds}` only for rooms this module created; rooms created before the module loaded are silent rather than lying about elapsed time (mod_time_restricted.lua:110-129).
7. `muc-room-destroyed` (priority 1, after Prosody's own handler at 0) stops the pending destroy timer so a manually ended room does not fire it (mod_time_restricted.lua:145-151).

## Rust design

Port inside the `xmpp` crate's MUC service (R-xs-010). Types: `TimeRestriction { created_at: Instant, limit: Duration, grace: Duration }` stored per room, and a room-level `tokio::task::JoinHandle` or `tokio::time::sleep` future cancelled on room destroy (fact 7). Blocked room names live in a `HashMap<String, Instant>` with a periodic sweep task (fact 5). On join, emit the json-message with `from` = room bare JID so client routing of fact 6 is unchanged. Grace semantics: the client countdown always ends at `limit`; only the actual destroy waits for `grace` (fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One shared interval wheel instead of one `tokio` timer per room | Fewer active timers at hundreds of concurrent rooms | low | Checklist item 5 (docs/10-performance-playbook.md#5): upstream holds one Lua timer per live room; at 10k rooms that is 10k timer entries. A single sweep task that checks stamps once per second bounds wakeup count. Keep destroy timing exact within the grace window |

## Tests and fixtures

Port `tests/prosody/mod_time_restricted_spec.js` (jitsi-meet:tests/prosody/mod_time_restricted_spec.js): countdown message on join, destroy at the limit, blocked re-create, blocked cleanup, timer stop on manual destroy. Fixtures under `muc/time-restricted/`: the join-time json-message and the destroy presence with the limit reason.

## Open questions

none.
