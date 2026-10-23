---
id: lib-jitsi-meet:modules/connectivity/NetworkInfo.ts
repo: lib-jitsi-meet
path: modules/connectivity/NetworkInfo.ts
lang: ts
loc: 62
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: low
requirements: [R-cl-002, R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/util/Listenable.ts]]"
---
## Purpose

`NetworkInfo` is a `Listenable` singleton holding one boolean, `isOnline`. The library has no detection logic; the embedding app pushes the state through `JitsiMeetJS.setNetworkInfo` (lib-jitsi-meet:modules/connectivity/NetworkInfo.ts:13-19).

## In the system

One instance exported at module scope (lib-jitsi-meet:modules/connectivity/NetworkInfo.ts:60-62). Updated by `JitsiMeetJS.setNetworkInfo` (lib-jitsi-meet:JitsiMeetJS.ts:650-652). Consumers subscribe to `NETWORK_INFO_EVENT`.

## Behavior notes

1. Default state is online (`isOnline: true`), and any non-`true` value updates the state to offline (lib-jitsi-meet:modules/connectivity/NetworkInfo.ts:28-31, 40-46).
2. Every update emits `NETWORK_INFO_CHANGED`, even when the value did not change (lib-jitsi-meet:modules/connectivity/NetworkInfo.ts:45).
3. The doc comment states consumers must still tolerate offline reality: the flag is a hint to pause operations, never proof of connectivity (lib-jitsi-meet:modules/connectivity/NetworkInfo.ts:48-53).

## Rust design

No port. Client behavior reference. A Rust headless client models the same one-flag snapshot with a change event; the "app-supplied, default online" contract matters for the reconnect logic tests in the xmpp crate.

## Performance opportunities

None applies. One boolean flip at event frequency (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
