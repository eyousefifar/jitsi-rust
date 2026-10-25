---
id: lib-jitsi-meet:modules/e2ee/ExternallyManagedKeyHandler.js
repo: lib-jitsi-meet
path: modules/e2ee/ExternallyManagedKeyHandler.js
lang: js
loc: 25
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: low
requirements: [R-cl-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/E2EEncryption.js]]"
---
## Purpose

`ExternallyManagedKeyHandler` is the `KeyHandler` subclass for externally supplied keys. It runs the E2EE context in shared-key mode and accepts an already-imported `CryptoKey` from the app (lib-jitsi-meet:modules/e2ee/ExternallyManagedKeyHandler.js:6-25).

## In the system

`E2EEncryption` constructs it when `config.e2ee.externallyManagedKey` is set (lib-jitsi-meet:modules/e2ee/E2EEncryption.js:18-21). The app calls it through `JitsiConference.setEncryptionKey` (JitsiConference.ts:5057). No Olm session and no SAS verification exist in this mode.

## Behavior notes

1. The constructor passes `{ sharedKey: true }` to the base `KeyHandler`, which reaches the worker as the `initialize` option (ExternallyManagedKeyHandler.js:11-13; KeyHandler.js:26; E2EEContext.js:58-61).
2. `setKey` wraps the given `encryptionKey` in `{ encryptionKey }` and posts it to the worker for all participants, ignoring the participant id (ExternallyManagedKeyHandler.js:22-24; Worker.ts:118-126).
3. The worker stores the key as-is without HKDF import, because the app already imported it (Worker.ts:124-126; Context.ts:254-256).
4. Decrypt failures do not ratchet in shared-key mode; the frame is dropped (Context.ts:144-147).
5. All lifecycle behavior (event wiring, enable, track setup) comes from the base class; this file adds no listeners.

## Rust design

No port. Behavior note for the server: this mode changes no signaling. The `e2ee.enabled` presence property still flows (KeyHandler.js:79), but no `e2ee.idKey.*` properties and no olm messages exist (OlmAdapter is never constructed; E2EEncryption.js:20-24). A Rust test client for this mode supplies one symmetric key out of band.

## Performance opportunities

None applies. The file is a 25-line constructor override with no data path.

## Tests and fixtures

No upstream test. No fixture needed: the wire surface is only the shared `e2ee.enabled` presence property already covered by the KeyHandler record.

## Open questions

1. The `kind` string in the receiver setup is passed but unused by the worker (E2EEContext.js:101-117). Resolve with a WebRTC API doc check when we build a headless client. blocked: WebRTC API doc check at headless-client build time
