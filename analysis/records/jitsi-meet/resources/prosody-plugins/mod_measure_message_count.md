---
id: jitsi-meet:resources/prosody-plugins/mod_measure_message_count.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_measure_message_count.lua
lang: lua
loc: 171
kind: source
priority: 1
target: xmpp
subsystem: xmpp.analytics
status: done
decision: port
risk: low
requirements: []
touchpoints: ["json-message (http://jitsi.org/jitmeet)", "muc-room-destroyed", "poll-created"]
rust_crates: [reqwest, serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

Counts chat messages and polls per conference and reports one Amplitude `conference_ended` event when the main room is destroyed. Loaded on both the main and the breakout MUC components; counters always live on the main room object (jitsi-meet:resources/prosody-plugins/mod_measure_message_count.lua:1-7).

## In the system

`mod_polls_component` fires the `poll-created` event this module counts (jitsi-meet:resources/prosody-plugins/mod_polls_component.lua:269; hook at mod_measure_message_count.lua:171). Room lookup and the tenant fields use `util.get_room_by_name_and_subdomain` and `is_healthcheck_room` (mod_measure_message_count.lua:24-27; util.lib.lua:147, 378). It sends the event with `net.http` (mod_measure_message_count.lua:90-95). With no `amplitude_api_key` it is a no-op (mod_measure_message_count.lua:16-19).

## Behavior notes

1. `on_message` counts only messages with a `<body>`; lobby and poll traffic has no body and is skipped (mod_measure_message_count.lua:97-104).
2. The sender session must carry `jitsi_web_query_room`; the room is resolved from query room plus prefix (mod_measure_message_count.lua:106-117).
3. The count increments `room._muc_messages_count` on the room object found through the query fields, so breakout-room messages accrue to the main room (mod_measure_message_count.lua:119-123; header 1-6).
4. `poll_created` increments `room._muc_polls_count` with the same resolution (mod_measure_message_count.lua:140-156).
5. On `muc-room-destroyed` (priority 1) it skips healthcheck rooms and, on the breakout component, skips the report; only main-room destroy sends (mod_measure_message_count.lua:127-138, 161).
6. The Amplitude payload carries `user_id`/`device_id` from `room._data.meetingId`, message and poll counts, tenant-mismatch flag, and duration from `room.created_timestamp` (mod_measure_message_count.lua:67-88).
7. `user_properties` add shard name, region, release, and the tenant subdomain from the room node (mod_measure_message_count.lua:31-33, 55-65).
8. `muc-occupant-left` latches `room.jitsi_meet_tenant_mismatch = true` when any leaving session had the mismatch flag (mod_measure_message_count.lua:162-169).

## Rust design

Port as an optional analytics task in the `xmpp` crate. Keep a per-room `MessageCounts { messages: u64, polls: u64, tenant_mismatch: bool }` map keyed by main-room id, written from the message and poll paths, flushed by the room-destroy event over an async channel to a reqwest worker. The HTTP call stays off the stanza path (fact 5 fires once per room).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Count with a lock-free atomic per room instead of the Lua table field write | Removes a shared-table write per chat message | low | Checklist (docs/10-performance-playbook.md#5) item 3: `on_message` runs per room message; an atomic add keeps it off any lock. At 100+ participants in chat-heavy meetings this is per-stanza work |

## Tests and fixtures

No upstream spec exists (none under tests/prosody). Fixtures: a destroyed-room JSON body captured against the documented Amplitude schema (mod_measure_message_count.lua:77-88), with counts asserted from a scripted session.

## Open questions

1. Does the module load on the lobby or visitors components anywhere, and does `poll-created` ever fire off the polls component. Resolve by grepping deployment configs for `measure_message_count`. blocked: deployment survey: measure_message_count placement across components (docker-jitsi-meet templates)
