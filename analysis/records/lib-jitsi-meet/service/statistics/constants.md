---
id: lib-jitsi-meet:service/statistics/constants.ts
repo: lib-jitsi-meet
path: service/statistics/constants.ts
lang: ts
loc: 1
kind: source
priority: 2
target: client
subsystem: client.statistics
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/statistics/constants.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
---
## Purpose

One constant: `LOCAL_JID = 'local'`, the pseudo-JID under which local participant stats are keyed.

## In the system

Consumed by `JitsiConferenceEventManager.ts` and `modules/statistics/statistics.ts`.

## Behavior notes

1. The literal `'local'` substitutes for a real JID in stats events for the local user (lib-jitsi-meet:service/statistics/constants.ts:1).

## Rust design

Behavior reference. Keep the sentinel string if the client workstream re-keys stats.

## Performance opportunities

None applies. Single constant (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins the value. No fixtures.

## Open questions

none.
