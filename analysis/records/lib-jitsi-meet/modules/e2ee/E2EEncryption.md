---
id: lib-jitsi-meet:modules/e2ee/E2EEncryption.js
repo: lib-jitsi-meet
path: modules/e2ee/E2EEncryption.js
lang: js
loc: 98
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: low
requirements: [R-cl-001]
touchpoints: ["https://jitsi.org/meet/e2ee"]
rust_crates: [nitro-modules]
perf_items: 0
tests_to_port: []
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ExternallyManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
---
## Purpose

`E2EEncryption` is the conference-facing facade over the key handlers. It picks `ExternallyManagedKeyHandler` or `ManagedKeyHandler` from config, exposes enable, key set, and SAS verification calls (lib-jitsi-meet:modules/e2ee/E2EEncryption.js:10-25).

## In the system

`JitsiConference` constructs it only when `isE2EESupported()` is true (lib-jitsi-meet:JitsiConference.ts:568-572). The conference delegates to it at JitsiConference.ts:5046 (`setEnabled`), 5057 (`setEncryptionKey`), 5073 (`startVerification`), 5091 (`markParticipantVerified`). `E2EEncryption.isSupported(config)` gates conference-level support (JitsiConference.ts:5030).

## Behavior notes

1. The constructor reads `config.e2ee.externallyManagedKey` and picks the handler; both handlers share the `KeyHandler` base (E2EEncryption.js:15-24).
2. `isSupported` returns false when: no externally managed key and `window.Olm` is missing; `e2ee.disabled` or `testing.disableE2EE` is set. It returns true when the browser supports insertable streams, or when `config.enableEncodedTransformSupport` and the browser supports encoded transform (E2EEncryption.js:33-46).
3. `setEnabled`, `isEnabled`, `setEncryptionKey`, `startVerification`, and `markParticipantVerified` are pure delegation (E2EEncryption.js:53-97).
4. `startVerification` and `markParticipantVerified` use optional chaining on `sasVerification`; they are silent no-ops for the externally managed handler, which has no Olm adapter (E2EEncryption.js:84-97; ExternallyManagedKeyHandler.js:6-25).

## Rust design

No port. Server relevance: the capability probe in fact 2 decides whether the client advertises `https://jitsi.org/meet/e2ee` in disco caps (lib-jitsi-meet:modules/xmpp/xmpp.ts:262, 495). Our XMPP crate must treat that cap as opaque (R-xs-004) and must not infer media behavior from it. A Rust headless test client would mirror the two-mode facade with a trait `KeyHandler { enable, set_key, sas }`.

## Performance opportunities

None applies. The facade has no data path and no per-message cost.

## Tests and fixtures

Behavior reference only. Fixture: a disco presence with the `https://jitsi.org/meet/e2ee` feature for the MUC fixture set, since the focus and the peers gate on it (ManagedKeyHandler initSessions filters participants by that feature, OlmAdapter.js:119).

## Open questions

1. `config.e2ee.externallyManagedKey` mode is used by our own apps for external key management; confirm the react app side contract. Resolve with a second pass on `jitsi-meet/react/features/e2ee`. blocked: second pass over jitsi-meet/react/features/e2ee for the externallyManagedKey contract
