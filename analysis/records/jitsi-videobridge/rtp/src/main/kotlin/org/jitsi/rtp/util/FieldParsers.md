---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt
lang: kt
loc: 42
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
---

## Purpose

Extension functions on `ByteArray` that read fixed-width big-endian wire fields as sign-clean unsigned values, plus one bit-field writer. They are the thin, named surface that RTP and RTCP header parsers call instead of touching raw indexes.

## In the system

Every header codec in the `rtp` module parses through these helpers. `RtpHeader` reads sequence number, timestamp, SSRC, and CSRCs with `getShortAsInt`/`getIntAsLong` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt:103-120). `RtcpHeader` reads version and report-count bit fields with `getBitsAsInt`, length with `getShortAsInt`, SSRC with `getIntAsLong`, and writes version and report count back with `putNumberAsBits` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt:60-86, 62, 72). Other callers found by grep: `RtcpSrPacket`, `RtcpSdesPacket`, `RtcpReportBlock`, `RedPacketParser`, `RtxPacket`, `TccHeaderExtension`, `HeaderExtensionHelpers`, `RtcpFbTccPacket`, `RtcpFbCcfbPacket`, `RtcpFbRembPacket`, `AbsSendTimeHeaderExtension`. The functions delegate to `ByteArrayExtensions` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt:35-54) and widen through `Unsigned` conversions (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt).

## Behavior notes

1. `getBitsAsInt(byteOffset, bitStartPos, numBits)` reads a bit field inside one byte via `Byte.getBits` and widens with `toPositiveInt` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt:30-31).
2. `putNumberAsBits(byteOffset, bitOffset, numBits, value)` truncates `value` with `toByte()` before the single-byte `putBits` write (FieldParsers.kt:33-35). A value wider than 8 bits silently loses its high bits; callers only use 2- and 5-bit fields (RtcpHeader.kt:62, 72).
3. `getByteAsInt`, `getShortAsInt`, `get3BytesAsInt`, `getIntAsLong` are fixed-width big-endian reads (8/16/24/32 bits) widened to sign-clean values (FieldParsers.kt:36-42). `getShortAsInt` on `0xFFFF` returns 65535, not -1.
4. All functions index the raw array without bounds objects; an out-of-range offset throws Kotlin's `IndexOutOfBoundsException` from array access, `unverified` against a specific call site.

## Rust design

Free functions on `&[u8]` in the shared wire-util module: `fn get_bits(buf: &[u8], byte_offset: usize, bit_start: u3, num_bits: u3) -> u8`, `fn put_bits(...)`, and `get_u8/get_u16/get_u24/get_u32` big-endian readers returning unsigned types directly. The Kotlin `*AsInt/AsLong` widening disappears: Rust unsigned types are sign-clean by construction, which is the whole job of the `Unsigned` conversions (fact 3). Bounds: return `Result` with an `OutOfBounds` error or slice with panicking asserts; choose `Result` at the packet-parse boundary where parse failures already degrade gracefully. Preserve fact 2's truncation semantics explicitly: the Rust `put_bits` takes the value already masked, so wide values are a compile-time or review-visible choice, not a silent `toByte()`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero; the functions return primitives.
2. Copies: zero beyond the field itself. In Kotlin each call walks a delegation chain (this file to `ByteArrayExtensions` to `Byte` extensions); in Rust it is one load plus a byte-swap.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: these run per header field per packet (`RtpHeader` alone calls four per packet). Cost after port is a single unaligned load; nothing breaks first.
6. Applied technique: checklist items 1 and 2; see the table row.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Inline big-endian loads on `&[u8]` (`u16::from_be_bytes` and friends) instead of the Kotlin delegation chain | Per-field read compiles to one load; removes three call layers on the per-packet path | low | Same wire semantics, fewer instructions (docs/10#5 item 2); the ported RtpPacket/RtcpHeader tests gate bit-exactness |

## Tests and fixtures

`tests_to_port` is empty: no dedicated upstream test exists for this file. Reason per docs/11 rule 3.1.2: behavior is pinned indirectly by the parser tests that exercise every function through `RtpPacketTest.kt` and the RTCP header tests (`RtcpHeader` round-trips version/report-count writes at RtcpHeader.kt:60-86). Port those with their records; a small direct unit test over `get_u24` and the bit-field helpers covers the 24-bit and sub-byte cases the parser tests reach least.

## Open questions

- none
