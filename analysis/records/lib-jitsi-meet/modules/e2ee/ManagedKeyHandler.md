---
id: lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js
repo: lib-jitsi-meet
path: modules/e2ee/ManagedKeyHandler.js
lang: js
loc: 232
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: medium
requirements: [R-cl-001, R-cl-003]
touchpoints: ["json-message@http://jitsi.org/jitmeet", "jitsi-participant-metadata presence"]
rust_crates: [ring]
perf_items: 1
tests_to_port: []
fixtures_needed: ["e2ee/", "muc/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/E2EEncryption.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/crypto-utils.ts]]"
---
## Purpose

`ManagedKeyHandler` is the self-managed key mode. It owns the local 256-bit media key, runs the Olm key exchange through `OlmAdapter`, and applies ratchet on join and rotation on leave with a 5 second debounce (lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js:14, 19-65).

## In the system

`E2EEncryption` constructs it as the default mode (lib-jitsi-meet:modules/e2ee/E2EEncryption.js:22-24). It owns an `OlmAdapter` and forwards its five events into `JitsiConferenceEvents.E2EE_*` emissions and `e2eeCtx.setKey` calls (ManagedKeyHandler.js:35-64, 185-221).

## Behavior notes

1. `_setEnabled(true)` awaits `olmAdapter.initSessions()`, generates a fresh 32-byte random key, distributes it with `updateKey`, and sets it locally with `conference.myUserId()` as the participant id (ManagedKeyHandler.js:83-92).
2. `_setEnabled(false)` sets the key to `false`, distributes that, then clears all participant Olm sessions (ManagedKeyHandler.js:89-97).
3. Participant join ratchets the current key after the local conference join, debounced 5 s (ManagedKeyHandler.js:54-59, 126-130).
4. Participant leave cleans up the worker context for that id and rotates the key, debounced 5 s (ManagedKeyHandler.js:136-142).
5. `_ratchetKeyImpl` ratchets in place: `ratchet(importKey(key))` produces the next key at the same index via `olmAdapter.updateCurrentMediaKey`. It sends nothing; every peer derives the same key by ratcheting its own copy (ManagedKeyHandler.js:164-175; doc/e2ee.md "Key ratcheting").
6. `_rotateKeyImpl` generates a new random key and increments the index through `updateKey`, which broadcasts key-info to every participant with a session (ManagedKeyHandler.js:150-157; OlmAdapter.js:181-229).
7. Presence property `e2ee.enabled = false` from a peer clears that peer's Olm session (ManagedKeyHandler.js:109-120).
8. SAS events map to conference events: `E2EE_VERIFICATION_READY` with the SAS bytes, `E2EE_VERIFICATION_AVAILABLE`, and `E2EE_VERIFICATION_COMPLETED` with success and error code (ManagedKeyHandler.js:198-221; JitsiConferenceEvents.ts:199-205).
9. Key material is `window.crypto.getRandomValues(new Uint8Array(32))`, 256 bits (ManagedKeyHandler.js:229-231).

## Rust design

No port. Contract for the corpus: the key lifecycle rules. Rotate on leave, ratchet on join, index only changes on rotation (fact 6), ratchet keeps the index (fact 5). A Rust mirror for our test client: `struct ManagedKeys { key: Option<[u8; 32]>, index: i64, rotate: Debounced, ratchet: Debounced }` with `ring::hkdf` for the ratchet salt `'JFrameRatchetKey'` (crypto-utils.ts:43). The debounce timers shape the observed message rate on the `json-message` channel; keep the 5 s value exact when generating test load.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Collapse the double key distribution at enable: `_setEnabled` awaits `initSessions` then sends key-info to every peer; `_onParticipantPropertyChanged` can also send key-info per peer (ManagedKeyHandler.js:83-92; OlmAdapter.js:1092-1115) | Avoids duplicate key-info messages in the join window | low | Checklist item 3: each key-info is an Olm encrypt plus a MUC private message round trip. Deduplicate by uuid tracking. Wire shape unchanged. |

No per-frame cost lives here. What breaks first at 10x scale: the `updateKey` fan-out sends one Olm-encrypted message per participant per rotation; with 100 peers that is 100 MUC private messages per leave event, amplified by the debounce window.

## Tests and fixtures

Behavior reference. Upstream reference tests: `OlmAdapter.spec.js` covers the adapter underneath (worklist priority 2). Fixtures: an olm session-init, session-ack, key-info, and key-info-ack JSON payload set plus the presence sequence `e2ee.idKey.*`, `e2ee.enabled` for the `e2ee/` and `muc/` fixture sets.

## Open questions

1. `_onParticipantLeft` cleans up the worker context with the id argument but `_onParticipantPropertyChanged` uses the participant object; verify no id mismatch across breakout room moves. Resolve with a breakout-room test pass. blocked: second pass over breakout-room participant-id flows (id vs object mismatch)
2. Ratchet-on-join assumes every peer holds the same key index. Confirm behavior when a peer joins while a rotation is in flight. Resolve with an `OlmAdapter.spec.js` second pass. blocked: second pass over OlmAdapter.spec.js for rotation-in-flight joins
