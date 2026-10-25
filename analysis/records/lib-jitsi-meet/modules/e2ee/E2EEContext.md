---
id: lib-jitsi-meet:modules/e2ee/E2EEContext.js
repo: lib-jitsi-meet
path: modules/e2ee/E2EEContext.js
lang: js
loc: 180
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: low
requirements: [R-cl-001, R-cl-003]
touchpoints: []
rust_crates: [nitro-modules]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/Worker.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
---
## Purpose

`E2EEcontext` is the main-thread proxy of the E2EE worker. It starts the `Worker`, attaches encode and decode transforms to each `RTCRtpSender` and `RTCRtpReceiver`, and forwards control messages: set enabled, set key, cleanup (lib-jitsi-meet:modules/e2ee/E2EEContext.js:23-62).

## In the system

`KeyHandler` is the only constructor caller (lib-jitsi-meet:modules/e2ee/KeyHandler.js:26). `KeyHandler` calls `handleReceiver` (KeyHandler.js:132), `handleSender` (KeyHandler.js:154), and `setEnabled` (KeyHandler.js:90). `ManagedKeyHandler` calls `setKey` and `cleanup` (lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js:92, 137, 156, 174, 188). The worker script URL comes from the `lib-jitsi-meet` script tag on the page (E2EEContext.js:31-40).

## Behavior notes

1. The constructor computes the worker URL from the `script[src*="lib-jitsi-meet"]` element and loads the worker through a Blob that calls `importScripts`, to avoid CORS issues (E2EEContext.js:31-52).
2. The first message to the worker is `{ operation: 'initialize', sharedKey }` (E2EEContext.js:58-61).
3. `handleReceiver` and `handleSender` are idempotent per sender or receiver object via the `kJitsiE2EE` symbol flag (E2EEContext.js:9, 96-99, 129-132).
4. Two browser APIs are supported. Modern path: `RTCRtpScriptTransform` with `{ operation, participantId }` options; the worker receives streams through `rtctransform` events. Legacy path: `createEncodedStreams()` transferred by postMessage (E2EEContext.js:101-117, 134-150).
5. `setKey(participantId, key, keyIndex)` posts `{ key, keyIndex, operation: 'setKey', participantId }` (E2EEContext.js:172-179).
6. `cleanup(participantId)` and `cleanupAll()` post matching operations; the worker deletes per-participant `Context` state (E2EEContext.js:70-85; Worker.ts:130-138).
7. The symbol-based guard means one transform chain per endpoint; re-adding a track cannot double-encrypt (E2EEContext.js:96-99).

## Rust design

No port. The boundary stays the worker: docs/05-client-integration-rn.md#5.4 [R-cl-003] keeps protocol logic in TypeScript. A Nitro native path for native apps would replace this proxy with a native transform, but native WebRTC exposes no insertable streams today (docs/05-client-integration-rn.md#8, fact 2). Record only the message contract: `initialize`, `encode`, `decode`, `setEnabled`, `setKey`, `cleanup`, `cleanupAll` with the field names above (Worker.ts:62-71).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Post key updates as transferable `ArrayBuffer` copies instead of structured-clone copies of `Uint8Array` (E2EEContext.js:172-179) | Removes one copy per key rotation on the main thread | low | Checklist item 1: key rotations are rare, but the payload crosses a worker boundary; transferables make it zero copy. No wire impact. |

None of the per-packet techniques apply here: this file never touches frames, only control messages and stream handles.

## Tests and fixtures

No upstream unit test targets this file directly; `Worker.spec.ts` covers the worker side (lib-jitsi-meet:modules/e2ee/Worker.spec.ts). No fixtures needed: the file has no wire surface.

## Open questions

1. `baseUrl` detection fails when lib-jitsi-meet is bundled without a script tag; the worker then loads from the entry point directory (E2EEContext.js:31-45). Resolve with the jitsi-meet webpack config record when it exists. blocked: webpack/bundling second pass (worker baseUrl resolution)
