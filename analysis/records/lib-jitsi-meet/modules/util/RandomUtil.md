---
id: lib-jitsi-meet:modules/util/RandomUtil.ts
repo: lib-jitsi-meet
path: modules/util/RandomUtil.ts
lang: ts
loc: 77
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
  - "[[lib-jitsi-meet:modules/util/UsernameGenerator.ts]]"
---
## Purpose

Random-string helpers: `randomInt`, `randomElement`, and `randomAlphanumStr` over an alphanumeric alphabet (lib-jitsi-meet:modules/util/RandomUtil.ts:4-50).

## In the system

Used by `UsernameGenerator` and id generation paths.

## Behavior notes

1. `randomAlphanumStr` builds strings character-by-character from the constant `ALPHANUM` alphabet using `Math.random` (lib-jitsi-meet:modules/util/RandomUtil.ts:37-47).
2. `randomInt(min, max)` is inclusive-exclusive over the range with Math.random (lib-jitsi-meet:modules/util/RandomUtil.ts:19-26).

## Rust design

No port. Rust analog: `rand` crate with the same alphabet; randomness is not security-relevant here.

## Performance opportunities

None applies. Trivial helpers (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
