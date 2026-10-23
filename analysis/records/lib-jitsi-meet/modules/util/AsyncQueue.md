---
id: lib-jitsi-meet:modules/util/AsyncQueue.ts
repo: lib-jitsi-meet
path: modules/util/AsyncQueue.ts
lang: ts
loc: 115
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
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

`AsyncQueue` is a serial (concurrency 1) task queue over `async-es`, with promise-style task submission and a `clear` that fails every pending task with `ClearedQueueError` (lib-jitsi-meet:modules/util/AsyncQueue.ts:9-37, 56-65).

## In the system

Used to serialize room operations such as presence sends so ordering is preserved.

## Behavior notes

1. Concurrency is hard-coded to 1; tasks run strictly in submission order (lib-jitsi-meet:modules/util/AsyncQueue.ts:34).
2. `clear()` fails all in-flight and queued tasks through their stored callbacks, then kills the underlying queue; callback errors are caught and logged (lib-jitsi-meet:modules/util/AsyncQueue.ts:56-65).
3. Task exceptions are caught, logged, and turned into callback errors; the callback map entry is deleted after each task (lib-jitsi-meet:modules/util/AsyncQueue.ts:42-51).

## Rust design

No port. Behavior reference. The Rust analog is a `tokio::mpsc` plus an ordered worker, with a shutdown path that fails pending futures with a typed error; the semantics above define the contract.

## Performance opportunities

None applies. Signaling-rate serialization, not a data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

none
