---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt
lang: kt
loc: 212
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: [R-mx-002, R-ar-003]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteBufferExtensionsTest.kt", "rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteBuffer.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
---
## Purpose

Fourteen helper names (16 overloads) on `java.nio.ByteBuffer`: pooled deep clone, 3-byte big-endian get/put, bit put helpers, hex rendering, sub-buffer slicing, data shifting, comparison, and concatenation. They mirror the `ByteArray` twin in [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt], because the code base reads packets both as arrays and as NIO buffers.

## In the system

Main-tree use is thin. The DTLS session-id logging wraps arrays into buffers and calls `ByteBuffer.toHex` (TlsClientImpl.kt:142, 148; TlsServerImpl.kt:125). Everything else with a production caller exists in the `ByteArray` twin instead: `put3Bytes`/`get3Bytes` on arrays feed RTCP report blocks and TWCC (RtcpReportBlock.kt:126-128; RtcpFbTccPacket.kt:496-498), and the bit helpers feed `RtcpHeader` (RtcpHeader.kt:65, 67). `clone` allocates through the rtp `BufferPool` (ByteBuffer.kt:30-39).

## Behavior notes

1. `ByteBuffer.clone` copies the whole capacity through `BufferPool.getArray`, resets position to 0, drops the mark, and flips the copy; it mutates the source position during the copy and restores it (ByteBuffer.kt:30-39). A readonly source is unhandled (TODO at ByteBuffer.kt:37).
2. `put3Bytes`/`get3Bytes` are big-endian 24-bit field accessors, both positional and relative (ByteBuffer.kt:52-80).
3. `putBits`/`putBitAsBoolean` do read-modify-write of one byte at an index (ByteBuffer.kt:87-97).
4. `subBuffer(start, size)` throws when the slice exceeds the limit and returns an independent `slice()` (ByteBuffer.kt:138-146).
5. `shiftDataRight` moves a span right by `numBytes`, byte by byte from the end, and may grow the limit up to capacity (ByteBuffer.kt:174-183). `shiftDataLeft` moves it left (ByteBuffer.kt:185-189).
6. `compareToFromBeginning` compares two buffers from position 0 (ByteBuffer.kt:194-198). `plus` concatenates two buffers through the pool (ByteBuffer.kt:204-212). `rewindOneByte` moves position back one (ByteBuffer.kt:44-46).
7. Verified by grep at analysis time: in the main tree, only `toHex` (fact: TlsClientImpl/TlsServerImpl lines above) has callers. `clone`, `subBuffer`, `shiftData*`, `compareToFromBeginning`, `plus`, `rewindOneByte`, and the `ByteBuffer` variants of `put3Bytes`/`get3Bytes`/`putBits` `clone`, `plus`, and `rewindOneByte` have no callers anywhere (not even in `ByteBufferExtensionsTest.kt`); `compareToFromBeginning` is used only by the test matchers in `rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/ByteBuffer.kt` and the nlj `test_utils` matcher; the rest appear only in `ByteBufferExtensionsTest.kt`.

## Rust design

Drop; do not port. Reason: `java.nio.ByteBuffer` cursor semantics have no Rust equivalent in the design — the port reads packets as `&[u8]` slices with explicit offsets, so position/limit/flip bookkeeping disappears. The two needs this file serves both move elsewhere: hex rendering is covered by the debug-formatting note in [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.md], and 24-bit big-endian field access is covered by the ported `ByteArrayExtensions` helpers used by RTCP and TWCC. The behavioral facts above remain the reference for any parser that must reproduce upstream field layouts (facts 2 and 5).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): no main-tree packet-path cost exists (fact 7). The ported replacements must keep the property that matters: field access with zero allocation and zero copy. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Dead-in-production helpers; the live one (`toHex`) is debug-only formatting |

## Tests and fixtures

No port. `ByteBufferExtensionsTest.kt` semantics for the 24-bit accessors carry over into the RTCP/TWCC parser tests listed by their own records. No fixture.

## Open questions

none.
