---
id: jitsi-meet:resources/prosody-plugins/mod_test_observer.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_test_observer.lua
lang: lua
loc: 93
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-011]
touchpoints: ["muc-room-pre-create/created/destroyed", "muc-occupant-pre-join/joined/left", "jibri iq@http://jitsi.org/protocol/jibri", "dial iq@urn:xmpp:rayo:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
---

## Purpose

Test-only instrumentation loaded on the conference MUC component. It records MUC lifecycle events, Jibri IQs, and Rayo dial IQs into a shared table that `mod_test_observer_http` serves over HTTP for test assertions. Never load in production (jitsi-meet:resources/prosody-plugins/mod_test_observer.lua:1-13).

## In the system

It shares state with `mod_test_observer_http` (main VirtualHost) through `module:shared` with an absolute path so both modules see one table across hosts (mod_test_observer.lua:6-13; mod_test_observer_http.lua:116-120). The HTTP side reads `shared.events`, `shared.rooms`, `shared.jibri_iqs`, `shared.dial_iqs`. It also keeps live room references so the VirtualHost-side module can query room state without cross-host room lookup (mod_test_observer.lua:33-42). IQ capture sits behind the jibri/rayo filters: an IQ blocked by `mod_filter_iq_jibri` or `mod_filter_iq_rayo` never arrives here, so absence is the assertion (mod_test_observer.lua:44-50).

## Behavior notes

1. Six tracked MUC events are appended to `shared.events` as `{event, timestamp, room, occupant}` entries at hook priority -1000, after all other handlers (mod_test_observer.lua:15-31).
2. Room references are added on `muc-room-created` and removed on `muc-room-destroyed`, both at priority -999 (mod_test_observer.lua:36-42).
3. The `iq/full` hook runs at priority 500, before mod_muc's own iq/full handler, so a re-routed IQ cannot hide it; only `set`/`get` are captured (mod_test_observer.lua:44-57).
4. The hook guards on the target host: only IQs addressed to this component are recorded, which skips the copies the MUC re-routes to occupant real JIDs on other hosts (mod_test_observer.lua:58-59).
5. Jibri IQs are reduced to from/to/action/recording_mode/app_data (mod_test_observer.lua:60-69).
6. Rayo dial IQs store from/to/dial_to plus every `<header name value>` child, with `JvbRoomName` and `JvbRoomPassword` pulled out, and the raw serialized stanza for byte-level assertions (mod_test_observer.lua:70-90).

## Rust design

No direct port. In the Rust test stack this becomes a test-support module in the `xmpp` crate behind a feature flag: an event bus subscriber that appends typed `MucEvent`, `JibriIq`, and `RayoDialIq` records into a shared `Arc<Mutex<TestObserverState>>`, exposed through the same HTTP routes as `mod_test_observer_http`'s port. Priorities 500/-999/-1000 must be reproduced in the middleware order so the capture semantics (before MUC routing, after all lifecycle handlers) stay identical.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): test-only code, never in production paths; unbounded table growth is acceptable because tests reset it via the HTTP DELETE routes.

## Tests and fixtures

No upstream spec of its own, so `tests_to_port` is empty; it is the assertion backend for `tests/prosody/mod_filter_iq_jibri_spec.js`, `mod_filter_iq_rayo_spec.js`, and the lifecycle specs. No fixtures; the port's contract is the HTTP surface of the `mod_test_observer_http` record.

## Open questions

none.
