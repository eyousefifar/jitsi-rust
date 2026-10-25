---
id: lib-jitsi-meet:modules/e2ee/OlmAdapter.js
repo: lib-jitsi-meet
path: modules/e2ee/OlmAdapter.js
lang: js
loc: 1362
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: high
requirements: [R-xs-010, R-xs-024, R-pr-003, R-cl-001]
touchpoints: ["json-message@http://jitsi.org/jitmeet", "jitsi-participant-metadata presence", "https://jitsi.org/meet/e2ee"]
rust_crates: [ring]
perf_items: 1
tests_to_port: []
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/E2EEncryption.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/E2EEErrors.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/SAS.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js]]"
---
## Purpose

`OlmAdapter` builds one libolm-encrypted channel between every pair of participants and runs the media-key exchange and SAS verification over it. It implements a JSON request-response protocol with nine message types, carried in MUC private messages (lib-jitsi-meet:modules/e2ee/OlmAdapter.js:47-66). Deep material and full wire shapes live in [OlmAdapter-notes.md](OlmAdapter-notes.md).

This is a behavior reference (decision adapt, docs/05). Server relevance is the top requirement: our XMPP crate must relay this signaling verbatim.

## In the system

`ManagedKeyHandler` is the only constructor caller and the only event consumer (lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js:29, 35-49). The adapter registers four conference listeners at construction: `ENDPOINT_MESSAGE_RECEIVED`, `CONFERENCE_LEFT`, `USER_LEFT`, `PARTICIPANT_PROPERTY_CHANGED` (OlmAdapter.js:85-89). Outbound transport is `conference.sendMessage(data, participantId)`, which becomes a MUC private message with a `json-message` body (OlmAdapter.js:1155-1157; JitsiConference.ts:4776-4807; ChatRoom.ts:1299-1323). Inbound transport is `JSON_MESSAGE_RECEIVED` from `ChatRoom` (ChatRoom.ts:1725; JitsiConferenceEventManager.ts:474-485). Per-participant olm state hangs off a symbol on the `JitsiParticipant` object (OlmAdapter.js:37, 474-478).

## Behavior notes

1. Every message uses one envelope: `{ type: 'olm', olm: { type: <msg-type>, data: {...} } }`. The message types are `session-init`, `session-ack`, `key-info`, `key-info-ack`, `sas-start`, `sas-accept`, `sas-key`, `sas-mac`, `error` (OlmAdapter.js:20-31).
2. Bootstrap creates an `Olm.Account` and an `Olm.Utility`; identity keys are published to presence as `e2ee.idKey.<keyType>` properties, so the wire names are `jitsi_participant_e2ee.idKey.curve25519` and `jitsi_participant_e2ee.idKey.ed25519` (OlmAdapter.js:325-347, 420-431; JitsiConference.ts:4622, 4639).
3. `initSessions` filters participants by the disco feature `https://jitsi.org/meet/e2ee`. The lexicographically smaller id initiates outbound sessions; inbound waits resolve through callbacks with a 10 s timeout (OlmAdapter.js:109-163; xmpp.ts:262).
4. `session-init.data` holds `{ idKey, otKey, signature, uuid }`. The receiver verifies the ed25519 signature over `{ idKey, otKey }` against the sender's presence `e2ee.idKey.ed25519`, then creates the outbound session (OlmAdapter.js:529-563, 1182-1216).
5. `session-ack.data` holds `{ ciphertext, idKey, signature, uuid }`. The receiver checks the uuid against `pendingSessionUuid`, verifies the signature over `{ idKey }`, runs `create_inbound_from`, removes the used one-time key, and applies the embedded key-info (OlmAdapter.js:593-668).
6. `key-info.data` holds `{ ciphertext, uuid }`. The ciphertext decrypts to `{ key: <base64|false>, keyIndex }`. Receipt emits `PARTICIPANT_KEY_UPDATED` and answers with `key-info-ack` carrying our own key-info (OlmAdapter.js:456-465, 675-709).
7. `updateKey` increments the key index, sends one key-info per participant that has a session, and waits for all acks with a 5 s per-message timeout (OlmAdapter.js:19, 181-229).
8. Late session setup: when a peer sets `e2ee.enabled = true` while we are also enabled, the smaller id sends `session-init` and then a `key-info` (OlmAdapter.js:1062-1115).
9. SAS follows the Matrix verification flow: `sas-start { transactionId }`, `sas-accept { commitment, transactionId }` with `commitment = sha256(pubKey + JSON.stringify(startContent))`, `sas-key { key, transactionId }` exchanged both ways, then `sas-mac { keys, mac, transactionId }` (OlmAdapter.js:350-372, 738-919, 1240-1285).
10. SAS bytes come from `sas.generate_bytes(info, 6)` with `info = "myId|myPubKey|theirId|theirKey"` in initiator or responder order, and render through `generateSas` (OlmAdapter.js:889-899; SAS.ts).
11. The SAS MAC covers both `ed25519:<pId>` and `curve25519:<pId>` with base info `'Jitsi-KEY_VERIFICATION_MAC' + myId + pId + transactionId`; the receiver requires both key ids or fails with `E2EE_SAS_MAC_MISMATCH` (OlmAdapter.js:947-1027, 1250-1269).
12. `markParticipantVerified` sends the SAS MAC only after the app confirms the out-of-band channel check; failure emits `PARTICIPANT_VERIFICATION_COMPLETED` with an `E2EEErrors` code (OlmAdapter.js:281-317; E2EEErrors.ts).
13. `USER_LEFT` and `CONFERENCE_LEFT` free the participant session, SAS object, pending uuid, and last key; on conference leave the account is freed (OlmAdapter.js:246-275, 485-503, 1042-1046).
14. Errors go back as `error` messages with `{ error: <string> }`; some are enum codes, some are free text (OlmAdapter.js:533, 543, 666, 1132-1145).
15. This tree signs and verifies the curve25519 keys against presence ed25519 keys, facts 4 and 5, and binds SAS to curve25519, fact 11. This is a hardening pass over the older upstream flow; treat the cited lines as the wire truth for this corpus.

## Rust design

No port. Three consumption paths (docs/05, [R-cl-001]):

1. Server tolerance. The `xmpp` crate relays these MUC private chat messages and presence properties untouched. It must not validate `olm` payloads (R-xs-010, R-xs-024). Full shapes are in [OlmAdapter-notes.md](OlmAdapter-notes.md).
2. Fixture models. The `protocol` crate adds opaque JSON fixture types for the envelope and the nine data shapes (R-pr-003, R-pr-001).
3. Optional Rust test client. Use `vodozemac`-style Olm/Megolm or port against `ring`: ed25519 sign and verify, sha256 commitment, HKDF ratchet. Candidate crate, unverified API parity with libolm session semantics; confirm before use. — blocker: needs the referenced upstream source (not under reference/)

## Performance opportunities

| Idea | Expected gain | Risk | First-principles check |
|---|---|---|---|
| Reuse one Olm encrypt per key-info broadcast instead of one encrypt per participant (OlmAdapter.js:206, `_encryptKeyInfo` per session) | None; sessions are pairwise, so per-session ciphertext is mandatory | none | Checklist item 1: the allocation count is per participant per rotation, not per frame. Upstream shape is already minimal; no change accepted. |

No other technique applies: the adapter never touches media frames. What breaks first at 10x scale: the join-time `session-init` storm, one message per pair member, plus 5 s timeout retries. Keep the 10 s wait (fact 3) when generating load.

## Tests and fixtures

Reference test: `OlmAdapter.spec.js` (lib-jitsi-meet:modules/e2ee/OlmAdapter.spec.js, worklist priority 2). Fixtures for `e2ee/`: the nine `olm` JSON payloads with real base64 key material, the presence sequence `jitsi_participant_e2ee.enabled` and `jitsi_participant_e2ee.idKey.*`, and a disco presence carrying the `https://jitsi.org/meet/e2ee` feature. Risk is high because the server must pass these unmodified; capture all fixtures from stock clients before the xmpp crate passes review (docs/11 section 3.1 rule 4).

## Open questions

1. `initSessions` has `TODO: retry failed ones` for outgoing sessions (OlmAdapter.js:129). Resolve by observing a stock client with one unresponsive peer. blocked: needs a stock-client observation with one unresponsive peer
2. The `e2ee.idKey` presence properties carry full base64 keys of both types; confirm Prosody does not cap presence size, so our xmpp crate needs no cap either. Resolve with the prosody plugin record. blocked: Prosody presence-size behavior verified during the xmpp crate port (no default cap expected; confirm against the Prosody clone then)
3. Whether jicofo needs to understand any `olm` message. Current evidence says no: the focus never appears in this file. Resolve with the jicofo e2ee grep in a second pass. resolved: confirmed: no jicofo olm consumer (grep hits are substring false positives in CodecUtil.kt); the focus never parses olm messages
