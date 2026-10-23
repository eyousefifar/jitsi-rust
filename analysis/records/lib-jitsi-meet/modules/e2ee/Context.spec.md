---
id: lib-jitsi-meet:modules/e2ee/Context.spec.ts
repo: lib-jitsi-meet
path: modules/e2ee/Context.spec.ts
lang: ts
loc: 243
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
tests_to_port: ["modules/e2ee/Context.spec.ts"]
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/crypto-utils.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Worker.ts]]"
---
## Purpose

Tests the E2EE `Context` frame encrypt/decrypt path: encode overhead, empty-frame passthrough, end-to-end round trip, and receiver ratcheting.

## In the system

Karma unit test. It builds a sender and receiver `Context` with a fixed 32-byte key (first byte 1, rest 0), drives `encodeFunction`/`decodeFunction` through fake controllers, and round-trips audio and video frames (lib-jitsi-meet:modules/e2ee/Context.spec.ts:71-243).

## Behavior notes

1. An encrypted audio or video frame carries exactly 30 bytes of overhead: 16 byte GCM tag, 12 byte IV, 1 byte IV length, 1 byte key index (lib-jitsi-meet:modules/e2ee/Context.spec.ts:95-126).
2. An empty audio frame (Opus DTX) passes through unmodified in both encode and decode, and does not break a TransformStream for subsequent frames (lib-jitsi-meet:modules/e2ee/Context.spec.ts:128-178).
3. The end-to-end test recovers the exact original bytes for audio and video (lib-jitsi-meet:modules/e2ee/Context.spec.ts:181-218).
4. After the sender ratchets the key (`ratchet(importKey(key))` then `setKey`), the receiver still decrypts, because the receiver ratchets forward on the incoming key index (lib-jitsi-meet:modules/e2ee/Context.spec.ts:220-241).

## Rust design

Port the frame format (plaintext || GCM tag, 12-byte IV, IV length byte, key index byte) and the ratchet step into the client Rust E2EE core (AES-GCM via `ring`/`aes-gcm`). The empty-frame rule and the 30-byte overhead are exact acceptance checks.

## Performance opportunities

None applies in the test itself. The production crypto must run per frame; keep allocations at zero per frame in the Rust port (docs/10-performance-playbook.md#5, one buffer, in-place tag append).

## Tests and fixtures

Port all seven cases to the client Rust E2EE module. Fixture `analysis/fixtures/e2ee/` should capture one encrypted audio frame produced by this Context for cross-implementation checks.

## Open questions

The source marks missing vectors as TODO: delta frames, unencrypted frame headers, different key lengths (lib-jitsi-meet:modules/e2ee/Context.spec.ts:20-27, 103, 120).
