---
id: lib-jitsi-meet:modules/e2ee/crypto-utils.ts
repo: lib-jitsi-meet
path: modules/e2ee/crypto-utils.ts
lang: ts
loc: 57
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: medium
requirements: [R-cl-001]
touchpoints: []
rust_crates: [ring]
perf_items: 1
tests_to_port: []
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
---
## Purpose

Three WebCrypto helpers define the SFrame-style key schedule: `deriveKeys` derives the AES-128-GCM frame key from master material with HKDF-SHA256, `ratchet` derives the next 256-bit master material, and `importKey` imports raw bytes as HKDF material (lib-jitsi-meet:modules/e2ee/crypto-utils.ts:1-57).

## In the system

`Context` imports all three (lib-jitsi-meet:modules/e2ee/Context.ts:3). `ManagedKeyHandler` imports `importKey` and `ratchet` for the join ratchet (ManagedKeyHandler.js:8). `Context.spec.ts` uses them in tests.

## Behavior notes

1. `deriveKeys` runs HKDF with hash SHA-256, empty info, salt `'JFrameEncryptionKey'`, and derives a 128-bit AES-GCM key with encrypt and decrypt usage. It returns `{ encryptionKey, material }` where material is the input unchanged (crypto-utils.ts:7-27).
2. `ratchet` runs HKDF with hash SHA-256, empty info, salt `'JFrameRatchetKey'`, and derives 256 bits. The output becomes the next master material (crypto-utils.ts:35-45).
3. `importKey` imports raw bytes with `'HKDF'` as the algorithm, non-extractable, with derive usages only (crypto-utils.ts:54-57).
4. The salts are wire-relevant constants. Any Rust port must reproduce them byte for byte or derived keys diverge silently (crypto-utils.ts:17, 43).
5. The scheme follows SFrame draft-omara sections 4.3.1 and 4.3.5.1 (crypto-utils.ts:5, 30-32).

## Rust design

No port. Rust mirror with `ring`: `hkdf::Salt::new(HKDF_SHA256, b"JFrameEncryptionKey")` for the frame key and `b"JFrameRatchetKey"` for the ratchet; AES-128-GCM via `ring::aead`. Keep `deriveKeys` returning both the derived key and the unchanged material, because the ratchet chain anchors on material, not on the frame key (fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One HKDF expansion with a longer block instead of two derive calls where both keys are needed together (facts 1 and 2) | Halves HKDF calls during ratchet storms | low | Checklist item 1: ratchet retries call `ratchet` plus `deriveKeys` per failed frame (Context.ts:150-156). The IKM and salts stay fixed, so one expand can feed both. |

## Tests and fixtures

No upstream unit test for this file. Fixture: fixed input material plus the expected 128-bit frame key and 256-bit ratchet output, under `e2ee/`. This golden vector locks the salt and info choices (fact 4).

## Open questions

1. The HKDF salt is used as the info-parameter style label; confirm the exact parameter mapping against a captured key schedule if a cross-implementation mismatch ever appears. Resolve by replaying the fixture through the Rust port. blocked: replay against a captured key schedule if a cross-implementation mismatch appears
