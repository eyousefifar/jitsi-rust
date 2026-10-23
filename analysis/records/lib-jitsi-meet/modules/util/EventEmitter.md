---
id: lib-jitsi-meet:modules/util/EventEmitter.ts
repo: lib-jitsi-meet
path: modules/util/EventEmitter.ts
lang: ts
loc: 23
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
  - "[[lib-jitsi-meet:modules/util/Listenable.ts]]"
---
## Purpose

Alias layer over the Node `EventEmitter` adding `addEventListener`/`removeEventListener` names used by the public API (lib-jitsi-meet:modules/util/EventEmitter.ts:8-22).

## In the system

Base of every event source in the library, directly or through `Listenable`.

## Behavior notes

1. No behavior change: the constructor binds the two aliases to the Node methods (lib-jitsi-meet:modules/util/EventEmitter.ts:16-22).

## Rust design

No port. The Rust analog is `tokio::sync::broadcast` or a typed callback registry per event kind; the alias exists only for DOM-style naming.

## Performance opportunities

None applies. Thin wrapper (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
