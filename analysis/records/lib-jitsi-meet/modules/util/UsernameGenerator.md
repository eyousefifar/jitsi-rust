---
id: lib-jitsi-meet:modules/util/UsernameGenerator.ts
repo: lib-jitsi-meet
path: modules/util/UsernameGenerator.ts
lang: ts
loc: 439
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
  - "[[lib-jitsi-meet:modules/settings/Settings.ts]]"
  - "[[lib-jitsi-meet:modules/util/RandomUtil.ts]]"
---
## Purpose

Generates friendly random display names: one entry from a large built-in first-name list plus a three-character alphanumeric suffix (lib-jitsi-meet:modules/util/UsernameGenerator.ts:432-437).

## In the system

Used by `Settings` and by apps that need a default display name.

## Behavior notes

1. The format is exactly `Name-xxx` where `xxx` is `randomAlphanumStr(3)`; the name list is several hundred entries (lib-jitsi-meet:modules/util/UsernameGenerator.ts:6-424, 432-437).
1. Structure (citation-gate pass, grep-verified): see `name` (UsernameGenerator.ts:433).

## Rust design

No port. If the Nitro client needs name generation, copy the list; otherwise irrelevant to the server stack.

## Performance opportunities

None applies. One random pick per generated name (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
