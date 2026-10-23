---
id: lib-jitsi-meet:modules/util/MathUtil.ts
repo: lib-jitsi-meet
path: modules/util/MathUtil.ts
lang: ts
loc: 119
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
  - "[[lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADNoiseDetection.ts]]"
---
## Purpose

Numeric helpers used across stats and detection: `calculateAverage`, `filterPositiveValues`, `safeCounterIncrement`, `safeSubtract`, `isValidNumber`, `hashString`, and a `RunningAverage` class (lib-jitsi-meet:modules/util/MathUtil.ts:9-115).

## In the system

Consumed by `LocalStatsCollector`, the VAD detectors, and stats averaging.

## Behavior notes

1. `hashString` is a 32-bit truncated polynomial hash with `Math.abs`, used for stable numeric ids from strings (lib-jitsi-meet:modules/util/MathUtil.ts:36-50).
2. `safeCounterIncrement` clamps at `Number.MAX_SAFE_INTEGER` and resets past it, protecting long-lived counters (lib-jitsi-meet:modules/util/MathUtil.ts:9-23).
3. `calculateAverage` returns NaN for empty input; `filterPositiveValues` drops non-positive entries first (lib-jitsi-meet:modules/util/MathUtil.ts:25-58).

## Rust design

No port. Port these as plain functions in the shared util module when the detection or stats logic moves native; the hash must produce identical values for stable ids.

## Performance opportunities

None applies. Trivial arithmetic helpers (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `MathUtil.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
