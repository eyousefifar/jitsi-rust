---
id: lib-jitsi-meet:modules/e2ee/Context.ts
repo: lib-jitsi-meet
path: modules/e2ee/Context.ts
lang: ts
loc: 398
kind: source
priority: 1
target: client
subsystem: client.e2ee
status: done
decision: adapt
risk: medium
requirements: [R-cl-001, R-cl-002]
touchpoints: ["jitsi-participant-metadata presence"]
rust_crates: [ring]
perf_items: 2
tests_to_port: []
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/Worker.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/E2EEContext.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/crypto-utils.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Context.spec.ts]]"
  - "[[lib-jitsi-meet:modules/red/red.ts]]"
---
## Purpose

`Context` is the per-participant frame cipher. It encrypts and decrypts one encoded media frame with AES-GCM. It owns a 16-slot key ring, a per-SSRC send counter, and the ratchet retry logic (lib-jitsi-meet:modules/e2ee/Context.ts:64-82).

This is a behavior reference, not a port target (docs/05-client-integration-rn.md; analysis/ANCHOR.md). The frame wire format is the contract the corpus must keep.

## In the system

The E2EE `Worker` creates one `Context` per participant id and one `sharedContext` in shared-key mode (lib-jitsi-meet:modules/e2ee/Worker.ts:19-32, 94-100). `Worker.handleTransform` binds `encodeFunction` or `decodeFunction` of the right `Context` into the frame `TransformStream` (Worker.ts:42-60). No other file constructs `Context`. The class holds all crypto state inside the worker; the main thread never sees keys.

## Behavior notes

1. The key ring has 16 slots because the trailer carries a 4-bit key id. Slot size bounds key rotation latency tolerance (Context.ts:5-8).
2. Cleartext header sizes: VP8 key frame 10 bytes, VP8 delta frame 3 bytes, audio 1 byte (Opus TOC). The map keys on `frame.type`; audio frames have no type (Context.ts:10-24).
3. Cipher is AES-GCM with a 96-bit IV that travels in the clear (Context.ts:25-29).
4. Ratchet window is 8 retries (Context.ts:31).
5. Frame trailer is 2 bytes at the end: `[IV_LENGTH, keyIndex]` (Context.ts:105-115, 322-325).
6. `_makeIV` packs SSRC (32 bit), RTP timestamp (32 bit), and a per-SSRC send count (32 bit, random start, mod 0xFFFF). The count increments on every frame (Context.ts:198-217).
7. `_decryptFrame` reads the trailer, locates the IV before it, treats the header bytes as AAD, and decrypts the rest. Output is a new buffer: header + plaintext (Context.ts:113-143).
8. On decrypt failure in shared-key mode the frame is dropped (returns undefined, Context.ts:144-147).
9. On decrypt failure in per-participant mode it ratchets: `deriveKeys(importKey(ratchet(material)))`, stores the new key in the current slot, and retries up to 8 times. After exhaustion it restores the initial key and drops the frame (Context.ts:149-173).
10. `setKey` imports raw bytes with HKDF and derives the AES-GCM subkey (`deriveKeys`); in shared-key mode it stores the pre-imported key object (Context.ts:249-275).
11. `encodeFunction` passes frames through when disabled or shorter than the header size (Opus DTX emits empty frames; reading their header throws) (Context.ts:299-310).
12. Encryption output layout: `header | ciphertext | IV | trailer`. Encrypt failure logs and drops the frame without enqueue (Context.ts:312-364).
13. `decodeFunction` reads the key id from the last byte, drops the frame when that ring slot is empty, and drops when decryption failed (Context.ts:373-396).

## Rust design

No port. A Rust mirror for a headless test client or a Nitro native module (docs/05 section 5) would be:

- `struct FrameContext { key_ring: [Option<KeyData>; 16], current: usize, send_counts: HashMap<u32, u32>, shared_key: bool, enabled: bool }` with `KeyData { encryption_key, material }` from `ring` HKDF-SHA256 and `ring::aead` AES-128-GCM.
- Functions `encode_frame(&mut self, frame: &mut EncodedFrame)` and `decode_frame(&mut self, frame: &mut EncodedFrame) -> bool`. Faithful port of facts 5 to 13. The ratchet salts are the literals `'JFrameEncryptionKey'` and `'JFrameRatchetKey'` (crypto-utils.ts:17, 43).
- The ratchet restore-after-8-failures rule (fact 9) is mandatory. It prevents permanent desync when a peer sends plaintext while it is still keyless.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse one output buffer and write cipher bytes in place instead of header-copy plus ciphertext-copy into a fresh `ArrayBuffer` (Context.ts:135-141, 342-355) | Removes one full copy per frame on both directions | low | Checklist item 2: two copies exist today (decrypt output assembly, encrypt output assembly); one suffices. Wire bytes stay identical. |
| Batch key derivation: cache ratchet results instead of two HKDF ops per failed frame (Context.ts:150-156) | Fewer WebCrypto calls during key transitions | low | Checklist item 3: ratchet storms happen exactly at key rotation with many pending frames; memoize forward ratchet steps. Keep semantics of fact 9 exact. |

Section 2 and 3 packet techniques otherwise do not apply. What breaks first at 10x scale: WebCrypto throughput per frame; it is the dominant cost.

## Tests and fixtures

Behavior reference tests live in `Context.spec.ts` (lib-jitsi-meet:modules/e2ee/Context.spec.ts, worklist priority 2). Fixtures needed: captured encrypted frames in the `header | ciphertext | IV | trailer` layout for VP8 key, VP8 delta, and Opus audio, plus a key-rotation trace that exercises the ratchet window. These gate any Rust mirror of this format (docs/08 section 8).

## Open questions

1. The 4-bit key id limits the ring to 16 slots. Confirm whether the react app ever wraps the index past 15 in practice. Resolve with a second pass on `jitsi-meet/react/features/e2ee`. blocked: second pass over jitsi-meet/react/features/e2ee for key-index wrap behavior
2. `TODO: notify the application about error status` (Context.ts:173) and the encrypt-failure log (Context.ts:359) mean frame drops are silent. Resolve by checking react-side stats if we ever surface drop counters. blocked: react-side stats second pass if the port surfaces frame-drop telemetry
