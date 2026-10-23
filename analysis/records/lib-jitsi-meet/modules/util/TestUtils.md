---
id: lib-jitsi-meet:modules/util/TestUtils.ts
repo: lib-jitsi-meet
path: modules/util/TestUtils.ts
lang: ts
loc: 14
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
links: []
---
## Purpose

One test helper: `nextTick(advanceTimer)` optionally advances the Jasmine fake clock, then yields on Node's `process.nextTick` (lib-jitsi-meet:modules/util/TestUtils.ts:8-14).

## In the system

Used by unit specs to flush promise chains after fake-time advancement.

## Behavior notes

1. Timer advancement happens before the tick yield, so timers and microtasks order deterministically in specs (lib-jitsi-meet:modules/util/TestUtils.ts:8-13).

## Rust design

No port. Rust tests use `tokio::time::pause`/`advance` for the same effect.

## Performance opportunities

None applies. Test-only code (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
