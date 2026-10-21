---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt
lang: kt
loc: 230
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: high
requirements: [R-mx-003]
touchpoints: [RTCP-FB, transport-cc]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
---

## Purpose

Status-vector-chunk accumulator for transport-cc feedback. It buffers up to 14 "delta sizes" (0, 1, or 2 bytes per reported packet) and emits them as one of the three 16-bit chunk encodings of draft-holmer-rmcat-transport-wide-cc-extensions-01: run-length (T=0), 1-bit symbol list (T=1,S=0), or 2-bit symbol list (T=1,S=1). It is a direct port of libwebrtc `TransportFeedback::LastChunk` (LastChunk.kt:25-34).

## In the system

`RtcpFbTccPacketBuilder` owns one instance while accumulating reports: `CanAdd`/`Add` per received packet, `Emit` when the chunk fills, and `EncodeLast` at build time (RtcpFbTccPacket.kt:159-185, 215-219). The parser side uses `Decode` plus `AppendTo` while walking the chunks of a received packet (RtcpFbTccPacket.kt:327-336). It has no other users. The [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]] record documents the 100 ms feedback cadence this feeds.

## Behavior notes

1. State: `size_`, `all_same_`, `has_large_delta_`, and a fixed 14-slot `delta_sizes_` array (`kMaxVectorCapacity = kMaxOneBitCapacity = 14`) (LastChunk.kt:218-228). No heap growth ever.
2. `CanAdd` decides whether the pending delta still fits the current chunk: always under 7 (two-bit capacity); under 14 only without large deltas; a run-length chunk only while all sizes equal (LastChunk.kt:46-57).
3. `Add` appends and maintains the `all_same_`/`has_large_delta_` flags; past capacity it counts but does not store (LastChunk.kt:60-67).
4. `Emit` encodes the densest full chunk: run-length if all same, else one-bit if exactly 14, else two-bit and shifts the remaining 7 sizes down, recomputing flags (LastChunk.kt:71-96).
5. `EncodeLast` flushes whatever remains without removing: run-length, two-bit (<=7), or one-bit (LastChunk.kt:99-103).
6. Chunk encodings: run-length `(symbol << 13) | run_len` with 13-bit run (145); one-bit `0x8000 | 14 bits` (171-177); two-bit `0xC000 | 14 bits` of 2-bit symbols (201-207).
7. `Decode(chunk, max_size)` dispatches on the top bits and clamps the count to `max_size`; run-length decode fills the backing array with the symbol (147-156, 179-186, 209-216).
8. `AppendTo` expands the chunk's sizes into the caller's list, run-length expanded (117-127).
9. The `Chunk` type is `Int` to dodge sign issues (LastChunk.kt:22-23); a Rust `u16` is the exact wire width.

## Rust design

`struct LastChunk { size: u8, all_same: bool, has_large_delta: bool, delta_sizes: [DeltaSize; 14] }` with `type Chunk = u16`, porting every function verbatim. It is pure logic: no async, no I/O, `#[inline]`-friendly. Property tests should assert encode/decode round trips over random size vectors. Fixed array means zero allocation for the entire TCC build/parse path; this struct is the reason the port needs no boxed state here.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this runs per reported packet (Add) and per chunk (Decode) inside the per-endpoint TCC path, so it is hot at 100+ endpoints. Allocations: zero (fixed array, LastChunk.kt:221). Copies: none (values by index). Locks: none. Syscalls: none. At 10x scale: O(1) per operation with 14-entry arrays; nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed array by value (upstream already has this shape; keep it in Rust) | Preserves zero-allocation behavior; no regression | low | The upstream design is already optimal here; the port must not regress it into a `Vec` (docs/10#2 S1) |

## Tests and fixtures

No standalone `LastChunkTest` exists upstream; `RtcpFbTccPacketTest.kt` covers it through builder/parser round trips, which is the acceptance gate. Add one Rust-side property test (random delta vectors, round trip) because LastChunk is pure logic and cheap to fuzz. Fixture `rtcp/tcc.bin` from the TCC record covers the wire bytes.

## Open questions

- none.
