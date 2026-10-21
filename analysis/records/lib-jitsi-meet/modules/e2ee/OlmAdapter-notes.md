# OlmAdapter notes — E2EE signaling wire shapes

Sidecar for `OlmAdapter.md`. All shapes verified against lib-jitsi-meet:modules/e2ee/OlmAdapter.js in this tree. All values are exact strings. The XMPP crate must relay these payloads verbatim; no server component parses them.

## 1. Transport

Outbound: `OlmAdapter._sendMessage` calls `conference.sendMessage(data, participantId)` (OlmAdapter.js:1155-1157). `JitsiConference.sendMessage` sees an object, sets `elementName = 'json-message'`, stringifies, and calls `sendPrivateTextMessage(to, ...)` (JitsiConference.ts:4776-4807). `ChatRoom.sendPrivateMessage` builds `<message to='<room-jid>/<nick>' type='chat'><json-message xmlns='http://jitsi.org/jitmeet'>JSON</json-message></message>` (ChatRoom.ts:1299-1323).

Inbound: the MUC private message fires `JSON_MESSAGE_RECEIVED`, which `JitsiConferenceEventManager` converts to `ENDPOINT_MESSAGE_RECEIVED(participant, payload)` (ChatRoom.ts:1725; JitsiConferenceEventManager.ts:474-485). Messages from unknown senders become `NON_PARTICIPANT_MESSAGE_RECEIVED` (JitsiConferenceEventManager.ts:481-484).

Presence: identity keys and the enable flag ride participant properties. `setLocalParticipantProperty('e2ee.enabled', b)` sends `<jitsi_participant_e2ee.enabled>true|false</jitsi_participant_e2ee.enabled>` (KeyHandler.js:79; JitsiConference.ts:4622, 4639; ChatRoom.ts:1185-1188). Identity keys send `jitsi_participant_e2ee.idKey.curve25519` and `jitsi_participant_e2ee.idKey.ed25519` (OlmAdapter.js:420-431). Note: element names contain dots; values are base64 strings or booleans as text.

Capability: disco feature `https://jitsi.org/meet/e2ee` (xmpp.ts:262, 495). `initSessions` and late-session setup filter on it (OlmAdapter.js:119, 1067).

## 2. Envelope

```
{
  "type": "olm",                       // JITSI_MEET_MUC_TYPE key is literally "type" (xmpp.ts:231)
  "olm": {
    "type": "<msg-type>",              // one of the nine types below
    "data": { ... }                    // per-type shape
  }
}
```

Message types and constants: `olm`, `error`, `key-info`, `key-info-ack`, `sas-accept`, `sas-key`, `sas-mac`, `sas-start`, `session-ack`, `session-init` (OlmAdapter.js:20-31). Request timeout 5000 ms (OlmAdapter.js:19). SAS byte count 6 (OlmAdapter.js:33). MAC info strings `Jitsi-KEY_VERIFICATION_MAC`, `Jitsi-KEY_IDS` (OlmAdapter.js:34-35).

## 3. Per-type data shapes

| type | direction | data fields | cites |
|---|---|---|---|
| `session-init` | joiner -> each peer | `idKey` (curve25519 b64), `otKey` (one curve25519 OTK b64), `signature` (ed25519 over `JSON.stringify({idKey, otKey})`), `uuid` (v4) | OlmAdapter.js:1201-1216 |
| `session-ack` | peer -> joiner | `ciphertext` (`{type: 0|1, body}`, libolm), `idKey` (responder curve25519 b64), `signature` (ed25519 over `JSON.stringify({idKey})`), `uuid` (echo) | OlmAdapter.js:574-586 |
| `key-info` | either, per rotation | `ciphertext` (`{type, body}`), `uuid` | OlmAdapter.js:202-211, 1103-1112 |
| `key-info-ack` | ack of key-info | `ciphertext` (`{type, body}`, sender's own key-info), `uuid` (echo) | OlmAdapter.js:691-699 |
| `error` | either | `error` (string, enum code or free text) | OlmAdapter.js:1134-1142 |
| `sas-start` | initiator | `transactionId` (uuid v4) | OlmAdapter.js:398-411 |
| `sas-accept` | responder | `commitment` (sha256 hex of `pubKey + JSON.stringify(startContent)`), `transactionId` | OlmAdapter.js:774-784, 1343-1345 |
| `sas-key` | both | `key` (base64 curve25519 SAS pubkey), `transactionId` | OlmAdapter.js:825-833, 905-913 |
| `sas-mac` | both, after app confirms | `keys` (MAC of sorted key-id list), `mac` (map `ed25519:<pId>`, `curve25519:<pId>` to MACs), `transactionId` | OlmAdapter.js:1272-1282 |

Decrypted key-info plaintext (inside olm `ciphertext`): `{ "key": "<base64>|false", "keyIndex": <number> }` (OlmAdapter.js:456-465).

## 4. State machine rules

1. Session direction: only the participant with the lexicographically smaller id sends `session-init` (OlmAdapter.js:120-124, 1067).
2. One session per peer; a second `session-init` for an existing session returns an error message (OlmAdapter.js:530-534).
3. `session-ack` must echo the pending `uuid`; wrong uuid returns `Invalid UUID` (OlmAdapter.js:598, 663-667).
4. Signature failures return `e2ee.session.invalid-key-signature`; missing presence ed25519 returns `e2ee.session.missing-key` (OlmAdapter.js:543-554, 607-625).
5. `updateKey` index increments per rotation; ratchet-on-join keeps the index (OlmAdapter.js:183-184, 236-240; ManagedKeyHandler.js:164-175).
6. SAS `commitment` binds the responder's ephemeral pubkey to the initiator's start content; mismatch emits `e2ee.sas.commitment-mismatched` (OlmAdapter.js:871-885).
7. SAS MAC verification requires both `curve25519:` and `ed25519:` key ids in `mac`; missing either emits `e2ee.sas.mac-mismatch` (OlmAdapter.js:980-992).
8. `markParticipantVerified` sends the MAC once (`sasMacSent` latch) after the app verifies the SAS out of band (OlmAdapter.js:309-316).

## 5. Server tolerance checklist (xmpp crate)

1. Relay MUC private `<message type='chat'>` with `json-message` children between occupants, any payload, no size policy beyond upstream Prosody limits (R-xs-010, R-xs-024).
2. Relay presence children with dotted element names `jitsi_participant_e2ee.enabled`, `jitsi_participant_e2ee.idKey.<keyType>`; preserve order and value text.
3. Advertise and store disco caps normally; the `e2ee` feature is opaque (R-xs-004).
4. Never parse, validate, or log `olm` payload contents at INFO level or above; keys and ciphertexts are sensitive.
5. Fixture set `e2ee/`: one captured payload per type plus the presence sequence; capture from stock browser clients (docs/08 section 8).
