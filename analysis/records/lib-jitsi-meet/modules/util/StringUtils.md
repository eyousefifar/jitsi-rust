---
id: lib-jitsi-meet:modules/util/StringUtils.ts
repo: lib-jitsi-meet
path: modules/util/StringUtils.ts
lang: ts
loc: 24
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
  - "[[lib-jitsi-meet:modules/util/MathUtil.ts]]"
---
## Purpose

One function: `integerHash`, a 31-based polynomial string hash kept 32-bit and absolute (lib-jitsi-meet:modules/util/StringUtils.ts:8-22).

## In the system

Used for stable numeric ids from strings.

## Behavior notes

1. The accumulation differs slightly from `MathUtil.hashString` (per-character truncation here, per-step truncation there); both return non-negative 32-bit values (lib-jitsi-meet:modules/util/StringUtils.ts:15-21).

## Rust design

No port. If a Rust path needs parity, port the exact loop; do not substitute another hash.

## Performance opportunities

None applies. Trivial helper (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
