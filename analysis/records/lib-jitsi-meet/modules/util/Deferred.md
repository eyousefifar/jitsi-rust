---
id: lib-jitsi-meet:modules/util/Deferred.ts
repo: lib-jitsi-meet
path: modules/util/Deferred.ts
lang: ts
loc: 49
kind: source
priority: 2
target: client
subsystem: client.util
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`Deferred` exposes a promise's `resolve`/`reject` plus an optional reject-on-timeout (lib-jitsi-meet:modules/util/Deferred.ts:8-48).

## In the system

Used by `JitsiMeetJS.joinConference` to wrap connection events into one promise (lib-jitsi-meet:JitsiMeetJS.ts:457, 535).

## Behavior notes

1. Resolving or rejecting clears any pending reject timeout, so a late timeout cannot reject after success (lib-jitsi-meet:modules/util/Deferred.ts:21-28).
2. `setRejectTimeout` rejects with a generic `Error('timeout')` (lib-jitsi-meet:modules/util/Deferred.ts:44-48).

## Rust design

No port. Rust analog: `tokio::sync::oneshot` plus `tokio::time::timeout`.

## Performance opportunities

None applies. One allocation per deferred operation (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
