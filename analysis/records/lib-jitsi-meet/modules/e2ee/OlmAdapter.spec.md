---
id: lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js
repo: lib-jitsi-meet
path: modules/e2ee/OlmAdapter.spec.js
lang: js
loc: 338
kind: test
priority: 2
target: client
subsystem: client.e2ee
status: done
decision: port
risk: medium
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/e2ee/OlmAdapter.spec.js"]
fixtures_needed: ["e2ee/olm/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/SAS.ts]]"
---
## Purpose

Tests Olm session establishment with key authentication and the SAS verification flow between two adapters.

## In the system

Karma integration test over the real `@matrix-org/olm` library. Two fake conferences exchange `session-init` messages through a JSON deep-clone transport, which models lossy delivery (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js:12-20, 233-237).

## Behavior notes

1. `buildSessionInit` shows the signed payload shape: `{ idKey, otKey, signature, uuid }` where the signature covers both keys (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js:162-188).
2. Sessions establish in both directions when signatures are valid (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js:240-254).
3. A session-init whose curve25519 key is substituted in transit, or whose signature is missing (an unpatched or downgrading peer), is rejected (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js:256-293).
4. SAS completes on both sides when each confirms after both SAS keys have been exchanged; the MAC covers the curve25519 key, and stripping that MAC entry in transit fails verification (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js:295-330).

## Rust design

Port to the client Rust E2EE core with `matrix-olm`/vodozemac bindings or a Rust olm implementation. The security invariants are the acceptance tests: signature over the full key payload, rejection on missing signature, MAC binding to the identity key.

## Performance opportunities

None applies. Per-participant session setup, not a media path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four scenarios (establish, substituted key, missing signature, SAS complete/stripped MAC) to the Rust E2EE core. Fixture `analysis/fixtures/e2ee/olm/` should hold one session-init blob as produced here.

## Open questions

none.
