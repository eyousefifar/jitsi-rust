---
id: lib-jitsi-meet:modules/e2ee/SAS.ts
repo: lib-jitsi-meet
path: modules/e2ee/SAS.ts
lang: ts
loc: 139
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
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
---

## Purpose

`SAS.ts` renders 6 SAS bytes into human-comparable forms: three decimal numbers or seven emoji pairs. The logic is borrowed from the Matrix JS SDK (lib-jitsi-meet:modules/e2ee/SAS.ts:4-10, 94-100).

## In the system

`OlmAdapter` imports `generateSas` and calls it once per SAS key exchange, after `sas.generate_bytes(info, 6)` (lib-jitsi-meet:modules/e2ee/OlmAdapter.js:15, 896-897). The result rides the `PARTICIPANT_SAS_READY` event to the UI; this file has no wire surface.

## Behavior notes

1. `generateDecimalSas` splits 5 bytes into three 13-bit or 14-bit fields and adds 1000 to each, so every number is 4 digits (SAS.ts:11-25).
2. `generateEmojiSas` reads 6 bytes as 7 base64-style 6-bit indices and maps each into a fixed 64-entry emoji table (SAS.ts:27-92, 101-114).
3. `generateSas` returns both forms under the keys `decimal` and `emoji` (SAS.ts:116-139).
4. The emoji table is positional and fixed; a port must copy the exact order or the emoji verification breaks against stock clients (SAS.ts:27-92).

## Rust design

No port. If a Rust test client ever renders SAS, port the two pure functions verbatim: `[u8; 6] -> (u16, u16, u16)` and `[u8; 6] -> [&str; 7]` with the same table. Both are total functions with no failure modes.

## Performance opportunities

None applies. The file runs once per verification, on 6 bytes.

## Tests and fixtures

No upstream unit test for this file. Fixture: a fixed `[u8; 6]` vector with the expected decimal triple and emoji list, under `e2ee/`, so a Rust port can golden-test both functions.

## Open questions

none.
