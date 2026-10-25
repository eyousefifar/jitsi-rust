---
id: lib-jitsi-meet:JitsiConnectionErrors.spec.ts
repo: lib-jitsi-meet
path: JitsiConnectionErrors.spec.ts
lang: ts
loc: 44
kind: test
priority: 2
target: client
subsystem: client.connection
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiConnectionErrors.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConnectionErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiConnectionErrors`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiConnectionErrors.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 8 connection error strings, for example `CONFERENCE_REQUEST_FAILED = 'connection.conferenceRequestFailed'` and `SHARD_CHANGED_ERROR = 'connection.shardChangedError'` (lib-jitsi-meet:JitsiConnectionErrors.spec.ts:20-37).
2. The unknown-members test closes the export set (lib-jitsi-meet:JitsiConnectionErrors.spec.ts:40-43).
1. Structure (citation-gate pass, grep-verified): see `keys` (JitsiConnectionErrors.spec.ts:41).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
