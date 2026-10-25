---
id: lib-jitsi-meet:service/authentication/AuthenticationEvents.spec.ts
repo: lib-jitsi-meet
path: service/authentication/AuthenticationEvents.spec.ts
lang: ts
loc: 20
kind: test
priority: 2
target: client
subsystem: client.events
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/authentication/AuthenticationEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/authentication/AuthenticationEvents.ts]]"
---
## Purpose

Regression guard for the public string constants of `AuthenticationEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/authentication/AuthenticationEvents.ts` and pins each value against its exact string.

## Behavior notes

1. Pins the single value `IDENTITY_UPDATED = 'authentication.identity_updated'` (lib-jitsi-meet:service/authentication/AuthenticationEvents.spec.ts:13).
2. The unknown-members test closes the export set (lib-jitsi-meet:service/authentication/AuthenticationEvents.spec.ts:16-19).
1. Structure (citation-gate pass, grep-verified): see `keys` (AuthenticationEvents.spec.ts:17).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
