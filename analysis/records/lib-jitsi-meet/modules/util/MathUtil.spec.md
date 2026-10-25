---
id: lib-jitsi-meet:modules/util/MathUtil.spec.ts
repo: lib-jitsi-meet
path: modules/util/MathUtil.spec.ts
lang: ts
loc: 27
kind: test
priority: 2
target: client
subsystem: client.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/util/MathUtil.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/util/MathUtil.ts]]"
---
## Purpose

Tests the `RunningAverage` accumulator.

## In the system

Karma unit test for `modules/util/MathUtil.ts`. `RunningAverage` backs rolling averages in the quality and stats code.

## Behavior notes

1. The vector 1, 3, 2, 6, 8 yields averages 1, 2, 2, 3, 4 after each `addNext`, that is a plain cumulative mean (lib-jitsi-meet:modules/util/MathUtil.spec.ts:4-26).
1. Structure (citation-gate pass, grep-verified): see `rAvg` (MathUtil.spec.ts:5).

## Rust design

Port as a Rust unit test on a `RunningAverage { sum, count }` struct. Two additions, one division, no allocation.

## Performance opportunities

None applies. Constant-time arithmetic (docs/10-performance-playbook.md#5).

## Tests and fixtures

Direct port to the client Rust core (or `crates/shared` if stats plumbing needs it). Vector: the 1/3/2/6/8 sequence above.

## Open questions

none.
