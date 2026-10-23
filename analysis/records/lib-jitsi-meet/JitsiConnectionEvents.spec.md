---
id: lib-jitsi-meet:JitsiConnectionEvents.spec.ts
repo: lib-jitsi-meet
path: JitsiConnectionEvents.spec.ts
lang: ts
loc: 42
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
tests_to_port: ["JitsiConnectionEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConnectionEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiConnectionEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiConnectionEvents.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 7 connection event strings, for example `CONNECTION_FAILED = 'connection.connectionFailed'` and `CONNECTION_REDIRECTED = 'connection.redirected'` (lib-jitsi-meet:JitsiConnectionEvents.spec.ts:19-35).
2. `CONNECTION_TOKEN_EXPIRED` uses snake_case `'connection.token_expired'` while most siblings use camelCase (lib-jitsi-meet:JitsiConnectionEvents.spec.ts:23, 33).
3. The unknown-members test closes the export set (lib-jitsi-meet:JitsiConnectionEvents.spec.ts:38-41).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
