---
id: jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_test_observer_http.lua
lang: lua
loc: 659
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: low
requirements: [R-xs-002, R-xs-007, R-xs-010]
touchpoints: ["muc#roomconfig forms", "MUC affiliations", "ASAP key server (kid -> PEM)"]
rust_crates: [axum, tokio, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_trace.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
---
## Purpose

Test-only HTTP control plane loaded on the main VirtualHost. It exposes the state `mod_test_observer` records plus live-mutation endpoints (session context injection, room data overrides, lobby toggling, affiliation writes, an access-manager mock, an OTLP trace sink, and ASAP public-key routes) that the `tests/prosody` specs drive over plain HTTP (jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua:1-12).

## In the system

It reads the shared tables of `mod_test_observer` through the absolute `module:shared` path of the MUC component (mod_test_observer_http.lua:116-120; mod_test_observer.lua:6-13). The ASAP key routes satisfy the key-server URL scheme `<server>/<sha256hex(kid)>.pem` built by `token/util.lib.lua` (token/util.lib.lua:296), so `mod_auth_token` can verify RS256 test tokens (mod_test_observer_http.lua:33-47, 139-166). The access-manager mock backs `mod_muc_auth_ban`'s ban checks (mod_test_observer_http.lua:17-25, 422-466). The OTLP routes receive the exports of `mod_trace` (mod_test_observer_http.lua:389-420).

## Behavior notes

1. Route table `GET/DELETE /events`, `/jibri-iqs`, `/dial-iqs` over the shared tables; DELETE replaces the shared table with a fresh one and returns 204 (mod_test_observer_http.lua:168-222).
2. Empty lists are encoded as literal `[]` because cjson would render an empty Lua table as `{}` (mod_test_observer_http.lua:170-171, 190-191).
3. `POST /sessions/context` walks `prosody.hosts[host].sessions[node].sessions[resource]` and sets `jitsi_meet_context_user`/`jitsi_meet_context_features` on the live c2s session, letting tests simulate token claims without a JWT (mod_test_observer_http.lua:229-259).
4. `GET /sessions/features` reads the live session features so post-bind mutations by other modules are visible; `GET /session-info` returns the resource-bind snapshot; `GET /session-live` reads `prosody.full_sessions` and reflects claim refreshes from stream resumption (mod_test_observer_http.lua:74-95, 266-292, 468-519).
5. Room mutation endpoints write `room._data` fields directly (participants_details, kicked/flip nicks, hideDisplayNameForGuests, breakout_rooms_active, max_occupants) using the shared live room references (mod_test_observer_http.lua:297-387).
6. `POST /rooms/lobby` fires the global `create-lobby-room`/`destroy-lobby-room` events and toggles members-only (mod_test_observer_http.lua:527-549).
7. `POST /rooms/affiliation` calls `room:set_affiliation(true, jid, affiliation)` (mod_test_observer_http.lua:554-572).
8. `GET /rooms` and `/rooms/metadata` expose occupant count, hidden state, meeting id, and `jitsiMetadata` (mod_test_observer_http.lua:574-655).
9. The access-manager mock is globally configured via POST and can simulate non-200 responses and non-JSON bodies to exercise `mod_muc_auth_ban`'s failure modes (mod_test_observer_http.lua:17-25, 428-466).
10. `resource-bind` capture registers on every active host at load and on later hosts through the global `host-activated` event, because the event fires per-host rather than globally (mod_test_observer_http.lua:97-114).

## Rust design

Port as the test-support HTTP server of the `xmpp` crate's integration harness (feature-gated, not shipped). One `axum` router with the same route names and JSON shapes as facts 1-9, backed by a shared `TestObserverState` (the port of `mod_test_observer`) and a handle into the running server (session map, room registry, MUC service). The ASAP key routes serve static PEM files at `<sha256(kid)>.pem` exactly as fact token/util's URL scheme requires. No performance work applies; the only fidelity requirement is that tests written against the upstream HTTP surface run unchanged against the Rust one.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): test-only control plane; correctness of the JSON shapes matters, throughput does not.

## Tests and fixtures

This module is itself test infrastructure; it backs `tests/prosody/mod_auth_token_spec.js`, `mod_muc_auth_ban_spec.js`, `mod_muc_displayname_spec.js`, `mod_muc_flip_spec.js`, `mod_trace_spec.js`, and the lifecycle specs (jitsi-meet:tests/prosody/). `tests_to_port` is empty because the module is the harness, not the behavior under test. No fixtures; the route table above is the contract.

## Open questions

1. Whether any spec depends on 404-vs-error-body details of the mutation routes. Resolve by diffing the spec expectations while porting the harness. Unverified. blocked: 404-vs-error-body spec expectations — diff the spec while porting the harness (spec in corpus)
