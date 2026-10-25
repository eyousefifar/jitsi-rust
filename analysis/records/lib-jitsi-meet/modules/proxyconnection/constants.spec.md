---
id: lib-jitsi-meet:modules/proxyconnection/constants.spec.ts
repo: lib-jitsi-meet
path: modules/proxyconnection/constants.spec.ts
lang: ts
loc: 29
kind: test
priority: 2
target: client
subsystem: client.proxyconnection
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/proxyconnection/constants.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/proxyconnection/constants.ts]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js]]"
---
## Purpose

Regression guard for the public string constants of `ACTIONS`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `modules/proxyconnection/constants.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins the 6 Jingle action strings of the proxy connection session: `INITIATE = 'session-initiate'`, `ACCEPT = 'session-accept'`, `TERMINATE = 'session-terminate'`, `TRANSPORT_INFO = 'transport-info'`, `CONNECTION_ERROR = 'connection-error-encountered'`, `UNAVAILABLE = 'unavailable'` (lib-jitsi-meet:modules/proxyconnection/constants.spec.ts:17-22).
2. The first four are standard XEP-0166 Jingle actions; the last two are jitsi extensions used over the proxy channel.
3. The unknown-members test closes the export set (lib-jitsi-meet:modules/proxyconnection/constants.spec.ts:25-28).
1. Structure (citation-gate pass, grep-verified): see `keys` (constants.spec.ts:26).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (Jingle action vocabulary)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
