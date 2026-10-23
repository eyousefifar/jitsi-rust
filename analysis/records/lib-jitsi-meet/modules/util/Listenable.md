---
id: lib-jitsi-meet:modules/util/Listenable.ts
repo: lib-jitsi-meet
path: modules/util/Listenable.ts
lang: ts
loc: 123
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
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/NetworkInfo.ts]]"
---
## Purpose

`Listenable` is the mixin-style base class giving every public object its own `eventEmitter` and the `on`/`off`/`once`/`addEventListener`/`removeEventListener`/`addCancellableListener` surface (lib-jitsi-meet:modules/util/Listenable.ts:8-98).

## In the system

Base class of `JitsiMediaDevices`, `NetworkInfo`, `JitsiConference`-adjacent objects, and the detection services.

## Behavior notes

1. `addCancellableListener` returns an unsubscribe closure, the pattern the app uses for scoped subscriptions (lib-jitsi-meet:modules/util/Listenable.ts:73-77).
2. All methods delegate to the single Node EventEmitter held per instance (lib-jitsi-meet:modules/util/Listenable.ts:17-19).

## Rust design

No port. Rust analog: per-object typed event handles; the cancellable-subscription shape maps to a guard object with `Drop`.

## Performance opportunities

None applies. Subscription plumbing (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
