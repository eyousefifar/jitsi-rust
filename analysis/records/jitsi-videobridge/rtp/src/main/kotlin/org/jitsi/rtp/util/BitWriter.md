---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitWriter.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/BitWriter.kt
lang: kt
loc: 73
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt]]"
---

## Purpose

Writes single bits and unaligned bit fields into one `ByteArray` with an incrementing bit cursor. It is the encode side that mirrors `BitReader`: the AV1 dependency-descriptor writer builds every outgoing descriptor with it.

## In the system

The only main-tree user is the AV1 dependency-descriptor writer. `Av1DependencyDescriptorHeaderExtension.write` constructs `BitWriter(buffer, offset, length)` over the extension region of the outgoing packet buffer and drives it from `writeMandatoryDescriptorFields`, `writeOptionalDescriptorFields`, and the per-frame writers (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt:158, 177-248; nested model `write` at 373-458). The re-encode path runs per forwarded AV1 packet when the projection rewrites the descriptor (see the Av1DD record's `reencodeDdExt` flow). Like the reader, the writer runs on one endpoint task per packet, so the mutable cursor needs no lock (R-mx-006).

## Behavior notes

1. Construction zeroes the whole target region `buf[byteOffset, byteBound)` with `Arrays.fill` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitWriter.kt:29-31). Writing is destructive: stale bytes in the region never survive.
2. `writeBit(true)` sets the most significant unset-first bit: mask `1 shl (7 - bitIdx)` or-ed into the byte, bounds-checked per bit, cursor advances (BitWriter.kt:33-44). A `false` bit only advances the cursor; the region is already zero from fact 1.
3. `writeBits(bits, value)` rejects values that do not fit, then emits bits most-significant first (BitWriter.kt:46-53).
4. `writeNs(n, v)` encodes the AV1 non-symmetric integer, mirroring `BitReader.ns`: for `n == 1` it writes nothing; otherwise `w` is the bit width of `n`, `m = (1 shl w) - n`, and it writes `w - 1` bits of `v` when `v < m`, else `w` bits of `v + m` (BitWriter.kt:55-69). The zero-bit `n == 1` case matches the reader, which consumes zero bits for `ns(1)` (BitReader.kt:101-115).
5. `remainingBits` reports `byteBound * 8 - offset` (BitWriter.kt:71-72). There is no explicit end-of-region check besides the per-bit `check`.

## Rust design

`struct BitWriter<'a> { buf: &'a mut [u8], bit_pos: usize, bit_len: usize }` borrowing the outgoing packet buffer mutably. Methods: `new(buf, byte_offset, byte_len)` performs the zero-fill of the region once (fact 1); `write_bit`, `write_bits(bits: u5, value: u32)`, `write_ns(n, v)`, `remaining_bits()`. Errors: one `BitWriterError` enum (`OutOfBounds`, `ValueTooLarge`) replacing Kotlin `IllegalStateException` and `IllegalArgumentException`; the AV1 writer maps it into its `Av1DdError` path. Keep the API shape identical to `BitReader` so the pair ports as a matched module. `write_ns` copies the arithmetic exactly; the `n == 1` early return stays (fact 4), because a generated count field of 1 must occupy zero bits on the wire.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero. The writer fills and mutates the caller's buffer.
2. Copies: zero. It writes into the packet buffer in place.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: cost is the per-bit loop in `writeBits`/`writeNs` with a div and mod per bit (facts 2-4), paid on every re-encoded AV1 descriptor. The zero-fill of fact 1 is one memset per write. Nothing else breaks first.
6. Applied technique: checklist item 2; see the table row.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Word-at-a-time writing that mirrors the BitReader accumulator (shared bit-cursor code, byte-flush on drop or on finish) | Removes the per-bit loop; one write per 8 bytes | medium | Descriptor bytes must stay bit-identical (R-mx-002); the Av1DD round-trip test gates it. The zero-fill rule (fact 1) must stay so `false` bits require no store. |

## Tests and fixtures

No dedicated upstream test exists for this file. Coverage comes through the AV1 dependency-descriptor round-trip: port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt`, which parses with `BitReader` and writes with `BitWriter` and compares bytes (see the Av1DD record's `tests_to_port`). That round-trip is the acceptance gate for this record too, so `tests_to_port` points at it instead of an empty list. Fixtures follow the Av1DD record (`rtp/`, `av1/`); none are needed for this file alone.

## Open questions

- none
