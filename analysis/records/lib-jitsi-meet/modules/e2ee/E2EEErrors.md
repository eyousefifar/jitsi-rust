---
id: lib-jitsi-meet:modules/e2ee/E2EEErrors.ts
repo: lib-jitsi-meet
path: modules/e2ee/E2EEErrors.ts
lang: ts
loc: 13
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: low
requirements: [R-pr-003]
touchpoints: ["json-message@http://jitsi.org/jitmeet"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
---
## Purpose

`E2EEErrors` is an enum of error code strings for the Olm key exchange and SAS verification. The codes travel in `olm.data.error` fields of `json-message` payloads (lib-jitsi-meet:modules/e2ee/E2EEErrors.ts:1-13).

## In the system

Only `OlmAdapter` imports it (lib-jitsi-meet:modules/e2ee/OlmAdapter.js:14). `OlmAdapter` sends the codes in error messages (OlmAdapter.js:543, 554, 611, 625, 293, 304) and emits them in `PARTICIPANT_VERIFICATION_COMPLETED` events (OlmAdapter.js:753, 807, 880, 959, 971, 989, 1007).

## Behavior notes

1. The enum holds 11 string constants with the `e2ee.` prefix (E2EEErrors.ts:1-13).
2. Olm session codes: `e2ee.olm.no-one-time-keys`, `e2ee.olm.session-already-exists`, `e2ee.olm.session-init-pending` (E2EEErrors.ts:2-4).
3. SAS codes: `e2ee.sas.channel-verification-failed`, `e2ee.sas.commitment-mismatched`, `e2ee.sas.invalid-sas-verification`, `e2ee.sas.keys-mac-mismatch`, `e2ee.sas.mac-mismatch`, `e2ee.sas.missing-key` (E2EEErrors.ts:5-10).
4. Session codes: `e2ee.session.invalid-key-signature`, `e2ee.session.missing-key` (E2EEErrors.ts:11-12).
5. Some inline error strings bypass the enum, for example `'Session already established'` and `'Invalid UUID'` (OlmAdapter.js:533, 666). The enum is not exhaustive on the wire.

## Rust design

No port. Mirror the strings as `&'static str` constants in the `protocol` crate fixture types when the e2ee message fixture lands (R-pr-001). A parser of `olm.data.error` must accept arbitrary strings; fact 5 forbids a closed enum on the wire (R-pr-003).

## Performance opportunities

None applies. This file holds constant strings. It has no runtime cost.

## Tests and fixtures

No upstream test. Fixture: one `olm` error payload per code, captured from a stock client, under `e2ee/`.

## Open questions

1. Does jitsi-meet (the app) branch on any of these codes for UI state? Resolve with a grep over `jitsi-meet/react/features/e2ee` in a second pass. blocked: second pass over jitsi-meet/react/features/e2ee
