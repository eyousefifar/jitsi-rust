---
id: lib-jitsi-meet:modules/util/EventEmitterForwarder.ts
repo: lib-jitsi-meet
path: modules/util/EventEmitterForwarder.ts
lang: ts
loc: 61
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
  - "[[lib-jitsi-meet:modules/util/EventEmitter.ts]]"
---
## Purpose

`EventEmitterForwarder` re-emits events from a source emitter onto a destination emitter, tracking each binding for later removal (lib-jitsi-meet:modules/util/EventEmitterForwarder.ts:8-23).

## In the system

Used where one object's events surface on another's emitter.

## Behavior notes

1. `forward(event, destEvent)` binds the destination's `emit` as the listener; validation rejects non-emitter arguments (lib-jitsi-meet:modules/util/EventEmitterForwarder.ts:16-23, 33-44).
2. `removeListeners(...events)` detaches only the previously forwarded bindings (lib-jitsi-meet:modules/util/EventEmitterForwarder.ts:51-60).

## Rust design

No port. Rust analog: a relay task that maps one mpsc/broadcast stream onto another emitter.

## Performance opportunities

None applies. Listener registration utility (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
