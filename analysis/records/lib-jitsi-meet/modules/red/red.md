---
id: lib-jitsi-meet:modules/red/red.ts
repo: lib-jitsi-meet
path: modules/red/red.ts
lang: ts
loc: 132
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/opus-red"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/red-encode"]
links:
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
---
## Purpose

`RFC2198Encoder` builds RFC 2198 redundant-encoding payloads in the browser's encoded-transform path: it packs up to N previous Opus frames plus the current one into one RED frame (lib-jitsi-meet:modules/red/red.ts:6-18, 57-60).

## In the system

Inserted as an `RTCRtpSender` encoded transform when `browser.supportsAudioRed()` and the config asks for RED (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:388-392). The `http://jitsi.org/opus-red` namespace in the SDP tells the bridge (docs/04).

## Behavior notes

1. Wire format implemented per RFC 2198: leading blocks are `1|block PT|timestamp offset|block length` headers with 14-bit timestamp offsets, then the final `0|block PT` header, then payloads in order (lib-jitsi-meet:modules/red/red.ts:61-115).
2. Timestamp offsets are computed modulo `2^32` with wraparound; a 16384-plus offset gap trims older frames from the redundancy set, bounding the payload (lib-jitsi-meet:modules/red/red.ts:83-92, 104).
3. `setRedundancy` resizes the frame ring while preserving the newest frames when growing and the oldest positions when shrinking (lib-jitsi-meet:modules/red/red.ts:25-40).
4. The encoder overwrites `encodedFrame.data` in place and appends the new frame to the ring (lib-jitsi-meet:modules/red/red.ts:124-127).

## Rust design

No port. Client behavior reference with a direct server-side lesson: the `bridge` crate must parse RFC 2198 blocks when `opus-red` is negotiated, including the 16384-gap trim semantics, because stock clients produce exactly this shape. Fixture `rtp/red-encode` (one RED frame with 2+ blocks) should feed a protocol-crate unit test.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native RED pack/unpack in the Nitro media module (docs/10 C1/C4 family) | Removes per-frame Uint8Array copies in JS | Fallback path must keep byte parity | docs/10-performance-playbook.md#3; per audio frame (50/s) the JS path allocates two buffers |

## Tests and fixtures

Upstream reference test: `red.spec.ts` (other agent's batch). Fixture `rtp/red-encode`: one encoded Opus frame plus a RED output capture. Required before any bridge-side RED parsing test passes.

## Open questions

1. The payload-size ceiling comment says "assume 1190 bytes or so" but the encoder does not enforce it (lib-jitsi-meet:modules/red/red.ts:80-81). Confirm whether the bridge enforces a max; resolve in the jitsi-videobridge RED records.
