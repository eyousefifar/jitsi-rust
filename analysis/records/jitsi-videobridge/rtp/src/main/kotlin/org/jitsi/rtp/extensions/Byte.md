---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt
lang: kt
loc: 101
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteExtensionsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]"
---
## Purpose

Bit-level helpers on a single `Byte`: read one bit, set or clear one bit or a masked bit group, write N bits, and read N bits. They exist because wire formats pack fields at sub-byte positions and Kotlin extensions cannot mutate `this`.

## In the system

Consumed mostly through the `ByteArray` wrappers in [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]: `RtcpHeader` reads the padding bit and writes the count bits (RtcpHeader.kt:65, 67 via `getBitAsBool`/`putBitAsBoolean`), `FieldParsers` reads arbitrary bit fields (FieldParsers.kt:31 via `getBits`), and the RED parser reads the follow bit (RedPacketParser.kt:152). The VP8 and VP9 depacketizers call `putBitWithMask` directly from Java (vp8 DePacketizer.java:426, 565; vp9 DePacketizer.java:198, 236, 303, 420).

## Behavior notes

1. Bit positions are big-endian within the byte: position 0 is the MSB, 7 the LSB (Byte.kt:19-26).
2. `getBit` masks with `1 shl (7 - bitPos)` and shifts down (Byte.kt:23-26). `getBitAsBool` is `getBit == 1` (Byte.kt:81).
3. `putBit` sets or clears one bit and returns a new byte (Byte.kt:34-38). `putBitWithMask` does the same for an arbitrary mask (Byte.kt:46-50).
4. `putBits` writes `numBits` from the left of `src`, looping one bit at a time (Byte.kt:66-75).
5. `getBits(bitStartPos, numBits)` includes the end bit — `getBits(4, 2)` reads bits 4 and 5 — and shifts them right (Byte.kt:88-101).
6. All functions are pure and allocation-free.

## Rust design

Drop; do not port as a module. Reason: these helpers are syntactic sugar over masks that Rust writes inline. The ported parsers (`RtcpHeader`, RED, VP8/VP9) encode the same bit positions as explicit constants and mask expressions, which the borrow checker and unit tests of those parsers verify. The one semantic contract to preserve in every ported parser: bit 0 is the MSB (fact 1), and field widths are inclusive (fact 5). Where a ported parser needs shared bit-field reads, a small `bitfield`-style helper inside `crates/bridge` media parsing is acceptable, but it is an implementation detail, not a ported API.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations zero; copies zero; no locks; no syscalls; at 10x scale the per-bit loop of `putBits` (fact 4) costs more than a single mask-merge but only runs in header writes, which are already in-place. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Pure single-byte arithmetic; the Rust port writes it inline with no measurable difference |

## Tests and fixtures

Upstream test `rtp/src/test/kotlin/org/jitsi/rtp/extensions/ByteExtensionsTest.kt` pins the bit-order semantics. Do not port it as a module test; instead the parser tests it feeds (`RtcpHeader`, RED, VP8/VP9 parser tests) must cover the same cases. No fixture needed.

## Open questions

none.
