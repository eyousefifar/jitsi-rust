---
id: jitsi-meet:resources/prosody-plugins/mod_muc_census.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_census.lua
lang: lua
loc: 114
kind: source
priority: 1
target: xmpp
subsystem: xmpp.observability
status: done
decision: port
risk: low
requirements: [R-xs-007]
touchpoints: ["HTTP GET /room-census", "stats-update event"]
rust_crates: [axum, serde_json]
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_census_spec.js"]
fixtures_needed: ["muc/census/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
---
## Purpose

An unauthenticated HTTP GET `/room-census` endpoint that reports every room on the main MUC component with participant count, creation time, and a leaked flag (jitsi-meet:resources/prosody-plugins/mod_muc_census.lua:9-27).

## In the system

It loads on the MUC component host through `module:depends("http")` and resolves the MUC service of `muc_mapper_domain_prefix .. "." .. module.host` (mod_muc_census.lua:46, 52-56, 100-108). Requests wrap in `util.async_handler_wrapper` (mod_muc_census.lua:41, 105; util.lib.lua:186). Healthcheck rooms are skipped with `util.is_healthcheck_room` (mod_muc_census.lua:33, 61; util.lib.lua:378). The leaked count is exported on each Prosody `stats-update` tick (mod_muc_census.lua:110-114).

## Behavior notes

1. A missing MUC service answers 400 (mod_muc_census.lua:53-56).
2. For each room it counts occupants through `room:each_occupant()`, then subtracts one for the focus (mod_muc_census.lua:60-77).
3. Leak detection: an occupant whose `o.jid` has no entry in `prosody.full_sessions` counts as missing; when every counted occupant is missing and the count is above zero the room is `leaked` (mod_muc_census.lua:70-83).
4. Each entry carries `room_name` (room jid), `participants`, `created_time` (unix ms from `room.created_timestamp`), and `leaked` (mod_muc_census.lua:85-90).
5. An empty list serializes as `[]`, not `{}`, because cjson encodes an empty table as an object (mod_muc_census.lua:94-96).
6. The response is HTTP 200 with body `{"room_census":[...]}` (mod_muc_census.lua:96-97).
7. The leaked room gauge is published on the stats-update interval, 60 seconds by default (mod_muc_census.lua:110-114).
8. The endpoint has no authentication and must stay on a controlled network path (mod_muc_census.lua:1-7, 25-27).

## Rust design

Port as a small axum route on the `xmpp` crate admin HTTP service (R-xs-007). It reads the room registry snapshot: `Vec<RoomCensus { room_name, participants, created_time, leaked }>`. Leak detection compares occupant connection ids against the live connection map; keep the same definition so monitoring stays compatible (fact 3). Keep the `[]` for empty list (fact 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serve from a snapshot rebuilt on a timer instead of walking all rooms per request | Removes O(rooms x occupants) work from the HTTP path | low | Checklist (docs/10-performance-playbook.md#5) item 5: with thousands of rooms, each census scrape walks every occupant (facts 2-3); monitoring polls it. A 30-second snapshot keeps the response identical for scrapers |

## Tests and fixtures

Port `tests/prosody/mod_muc_census_spec.js` (jitsi-meet:tests/prosody/mod_muc_census_spec.js). Fixtures in `muc/census/`: a two-room census body, a leaked-room body, and an empty body with `[]`.

## Open questions

1. Whether monitoring in docker-jitsi-meet parses the `leaked` field. Resolve by checking the exporter configs; it decides if the field is contract or debug. blocked: monitoring consumer survey for the leaked field (docker-jitsi-meet exporter configs)
