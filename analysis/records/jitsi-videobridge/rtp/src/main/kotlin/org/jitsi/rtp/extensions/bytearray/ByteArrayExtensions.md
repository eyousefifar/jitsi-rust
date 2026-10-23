---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt
lang: kt
loc: 154
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: replace
risk: low
requirements: [R-mx-002, R-ar-003]
touchpoints: [RTP, RTCP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensionsKtTest.kt", "rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteArray.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt]]"
---
## Purpose

The workhorse byte-array helpers for wire parsing and writing: fixed-width big-endian field access (16/24/32-bit), bit-level read-modify-write, span shifting, pooled clone and concatenation, hex rendering, and a segment hash. Nearly every wire-format class in the rtp library touches this file.

## In the system

`RtcpHeader` reads and writes flags through the bit helpers (RtcpHeader.kt:65, 67). RTCP report blocks and transport-cc feedback read and write the 24-bit fields (`get3Bytes`/`put3Bytes` via `FieldParsers.get3BytesAsInt`, FieldParsers.kt:40; RtcpReportBlock.kt:126-128; RtcpFbTccPacket.kt:496-498). `AbsSendTimeHeaderExtension` writes its 24-bit timestamp with `put3Bytes` (AbsSendTimeHeaderExtension.kt:52). `Packet.payloadVerification` hashes with `hashCodeOfSegment` (Packet.kt:19, 41). The RED parser reads bits through the wrappers (RedPacketParser.kt:152). The 16/32-bit accessors delegate to `org.jitsi.utils.ByteArrayUtils`, an external jitsi-utils class (`unverified` in `reference/`).

## Behavior notes

1. `getShort`/`putShort`/`get3Bytes`/`put3Bytes`/`getInt`/`putInt` are positional (explicit index) big-endian accessors delegating to jitsi-utils (ByteArrayExtensions.kt:49-54).
2. `get3Bytes` reads an unsigned 24-bit value into an `Int`; `put3Bytes` writes the right-most 3 bytes (fact 1; also ByteBuffer.kt:52-62 for the same layout).
3. Bit helpers `putBits`, `getBitAsBool`, `putBitAsBoolean` are one-byte read-modify-write wrappers over [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt] (ByteArrayExtensions.kt:35-47). Bit 0 is the MSB.
4. `shiftDataRight`/`shiftDataLeft`/`shiftData` move a byte span by a delta; `shiftDataRight` throws on a negative count (ByteArrayExtensions.kt:66-91). Verified by grep at analysis time: no main-tree callers — only the rtp extension tests use them.
5. `cloneFromPool` (ByteArrayExtensions.kt:93-97) and the `plus` concatenation operator (99-105) allocate through `BufferPool.getArray`; grep shows zero callers anywhere in the tree.
6. `toHex` renders with a space every 4 bytes and a newline every 16 (ByteArrayExtensions.kt:112-137). Debug use only (see the `ByteArrayBuffer` and `ByteBuffer` records for call sites).
7. `hashCodeOfSegment(start, end)` computes `result = 31 * result + byte` over the clamped segment (ByteArrayExtensions.kt:142-148). It feeds `payloadVerification` on `Packet` (Packet.kt:41) and the debug `PayloadVerificationPlugin`.
8. `ByteArrayUtils.emptyByteArray` is a zero-length pooled array (ByteArrayExtensions.kt:150-154).

## Rust design

Replace with a small `wire` module in the media crate; keep the semantics, lose the Kotlin surface.

- Field access becomes explicit big-endian reads over slices: `u16::from_be_bytes`, `u32::from_be_bytes`, plus a 24-bit helper `fn get_u24(b: &[u8], at: usize) -> u32` and `put_u24`. Names and layout follow facts 1-2; RTCP and TWCC parsers depend on exact positions.
- Bit access becomes inline masks or a tiny `get_bits`/`set_bits` pair honoring MSB-first ordering (fact 3).
- `shiftData*`, `cloneFromPool`, `plus`, and `emptyByteArray` are dead (facts 5) and are not ported; where the port needs a shifted span it writes a fresh buffer from a pool handle (R-ar-003).
- `hashCodeOfSegment` ports verbatim (fact 7) so `payloadVerification` strings match upstream byte for byte in debug output.
- `toHex` ports as a debug formatter behind log-level checks.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: the live helpers do none (positional reads and writes only). The Rust design keeps zero.
2. Copies: zero for accessors; the ported `put_u24` writes in place inside the pooled packet buffer (docs/10#2 S4).
3. Locks: none.
4. Syscalls: none.
5. At 10x scale: nothing here is the bottleneck; the accessors are a few instructions each.
6. Technique: S4 (zero-copy in-place rewrite) applies to the write helpers; no other.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Unaligned `u16`/`u32`/`u24` reads over the packet slice with no intermediate buffers | Field access compiles to one load-plus-swap per field | low | Checklist items 1-2: upstream already reads positionally with no copy; Rust `from_be_bytes` keeps that shape (docs/10#2 S4) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensionsKtTest.kt` for the field-access and bit semantics; its cases become the Rust `wire` module tests. No wire fixture needed — pure functions.

## Open questions

- The exact read/write implementations live in external jitsi-utils `ByteArrayUtils` and are `unverified` here. Endianness is certain from the callers, but confirm shift order (especially the signed `Int` handling in `readInt`) against jitsi-utils when porting the 32-bit helpers.
