---
id: lib-jitsi-meet:JitsiConferenceErrors.spec.ts
repo: lib-jitsi-meet
path: JitsiConferenceErrors.spec.ts
lang: ts
loc: 92
kind: test
priority: 2
target: client
subsystem: client.conference
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiConferenceErrors.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConferenceErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiConferenceErrors`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiConferenceErrors.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 22 conference error strings and 6 `AUTH_ERROR_TYPES` values. Examples: `AUTHENTICATION_REQUIRED = 'conference.authenticationRequired'` and `VIDEOBRIDGE_NOT_AVAILABLE = 'conference.videobridgeNotAvailable'` (lib-jitsi-meet:JitsiConferenceErrors.spec.ts:35-61).
2. `AUTH_ERROR_TYPES.ROOM_UNAUTHENTICATED_ACCESS_DISABLED` carries the value `'authentication-required'`, not a `conference.*` string (lib-jitsi-meet:JitsiConferenceErrors.spec.ts:40).
3. The unknown-members test fails on any export beyond the destructured list, so the set is closed (lib-jitsi-meet:JitsiConferenceErrors.spec.ts:88-91).
4. The same strings appear twice: once as top-level re-exports, once on the `JitsiConferenceErrors` object (lib-jitsi-meet:JitsiConferenceErrors.spec.ts:65-85).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
