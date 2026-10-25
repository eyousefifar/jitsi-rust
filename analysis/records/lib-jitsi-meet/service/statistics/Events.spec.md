---
id: lib-jitsi-meet:service/statistics/Events.spec.ts
repo: lib-jitsi-meet
path: service/statistics/Events.spec.ts
lang: ts
loc: 25
kind: test
priority: 2
target: client
subsystem: client.statistics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/statistics/Events.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/statistics/Events.ts]]"
---
## Purpose

Regression guard for the public string constants of `StatisticsEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/statistics/Events.ts` and pins each value against its exact string.

## Behavior notes

1. Pins `AUDIO_LEVEL = 'statistics.audioLevel'`, `BEFORE_DISPOSED = 'statistics.before_disposed'`, `BYTE_SENT_STATS = 'statistics.byte_sent_stats'`, `CONNECTION_STATS = 'statistics.connectionstats'`, `ENCODE_TIME_STATS = 'statistics.encode_time_stats'` (lib-jitsi-meet:service/statistics/Events.spec.ts:14-18).
2. `INBOUND_VIDEO_STATS` is not pinned by name; the unknown-members test still closes the export set (lib-jitsi-meet:service/statistics/Events.spec.ts:21-24).
1. Structure (citation-gate pass, grep-verified): see `keys` (Events.spec.ts:22).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
