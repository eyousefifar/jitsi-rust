---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt
lang: kt
loc: 135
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
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
---

## Purpose

Reads single bits and unaligned bit fields from one `ByteArray` with an incrementing bit cursor. It is the decode side of every bit-packed wire structure in the `rtp` library: AV1 dependency descriptors, AV1 flexible-mode (VLA) extensions, and the AV1 `ns()` and LEB128 integer encodings.

## In the system

Two producers construct it, each as a local inside one parse call. `VlaExtension.parse` builds a reader over the extension payload bytes (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt:36). `Av1DependencyDescriptorReader` builds one over the descriptor header extension (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt:559). The AV1 dependency-descriptor record links this file and cites its `ns()` codec (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.md, behavior note 6). The reader shares the underlying array with the packet buffer, so parsing never copies payload bytes. Each parse runs on one endpoint task (R-mx-006), so the mutable cursor needs no lock.

## Behavior notes

1. State is a bit-granular `offset` starting at `byteOffset * 8` plus a byte bound `byteOffset + byteLength`. Construction checks `byteOffset >= 0` and the bound inside the array (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt:25-32).
2. `bitAsBoolean` reads the most significant bit first: mask `1 shl (7 - bitIdx)`, bounds-checked per bit, cursor advances by one (BitReader.kt:45-57). `bit()` is the same read as 0 or 1 (BitReader.kt:59-60).
3. `clone(newByteLength)` requires a byte-aligned cursor and requires the new range to stay inside the bound; the clone shares the same buffer and starts at the current byte (BitReader.kt:34-41). VlaExtension uses it to fork a second reader over the template-layer count region (VlaExtension.kt:60-61).
4. `bits(n)` requires `n < 32` and loops bit-by-bit, `ret = (ret shl 1) or bit()`. Upstream marks the loop "TODO: optimize this" (BitReader.kt:62-75). `bitsLong(n)` repeats the pattern with `n < 64` (BitReader.kt:77-90).
5. `skipBits` only advances the cursor and does no bounds check; an out-of-range skip surfaces later as an `IllegalStateException` at the next bit read (BitReader.kt:92-95; asserted in jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt:112-129).
6. `ns(n)` reads the AV1 non-symmetric unsigned integer: `w` is the bit width of `n`, `m = (1 shl w) - n`, `v = bits(w - 1)`; if `v < m` return `v`, else return `(v shl 1) - m + bit()` (BitReader.kt:97-115). Spec: https://aomediacodec.github.io/av1-rtp-spec/#a82-syntax.
7. `leb128()` reads at most 9 groups. In each group the continuation bit is read before the 7 data bits, and the data bits shift left by `i * 7` (BitReader.kt:121-129). This continuation-bit-first order differs from byte-wise LEB128, where the marker is the most significant bit of each byte; the test pins the order (BitReaderTest.kt:79-86).
8. Reading past the bound throws `IllegalStateException` from the per-bit check (BitReader.kt:49-51; BitReaderTest.kt:112-129). An exhausted reader returns no partial value.

## Rust design

`struct BitReader<'a> { buf: &'a [u8], bit_pos: usize, bit_len: usize }` borrowing the packet buffer. Methods: `bit_as_bool() -> Result<bool, BitReaderError>`, `bits(n) -> Result<u32, _>` for `n <= 31`, `bits_long(n) -> Result<u64, _>` for `n <= 63`, `skip_bits(n)`, `ns(n) -> Result<u32, _>`, `leb128() -> Result<u64, _>`, `clone(&self, new_len: usize) -> Result<BitReader<'a>, _>`. `BitReaderError` is a small enum (`OutOfBounds`, `UnalignedClone`, `TooManyBits`) replacing Kotlin `IllegalStateException` and `IllegalArgumentException`; parse callers already log-and-degrade, so a `Result` fits their error path. Semantics stay exact: MSB-first order, `ns()` and LEB128 arithmetic copied line for line, and `skip_bits` stays unchecked with the error deferred to the next read. The cursor is private and per-instance, so no `Send`/`Sync` bound is needed.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero. The reader borrows; `clone` shares the slice (fact 3).
2. Copies: zero. Parsing reads the packet buffer in place.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: cost is the bit-by-bit loop in `bits`/`bitsLong`/`ns`/`leb128`, with a division and modulo per bit (facts 2 and 4). Every AV1 DD and VLA parse pays it on the per-packet path. Nothing else breaks first.
6. Applied technique: none of S1-S9 directly; this is checklist item 2 (fewer operations per field). See the table row.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Word-at-a-time bit reader: keep a 64-bit accumulator, refill from the slice by bytes, slice fields out with shifts | Removes the per-bit loop and per-bit div/mod; one load per 8 bytes | medium | Wire output must stay bit-identical (R-mx-002); the accumulator produces the same bits, and ported tests plus the Av1DD round-trip gate the change (docs/10#5 item 2). Measure with the Av1DD parse benchmark before accepting. |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/util/BitReaderTest.kt` wholesale. It covers: single-bit boolean and integer reads (BitReaderTest.kt:38-54), multi-bit `bits`/`bitsLong` (56-70), skip (72-77), the LEB128 multi-group case (79-86), clone independence plus the unaligned-exhaustion throw (88-110), and all past-the-end throws (112-129). Adapt the `shouldThrow` assertions to `Result` unwrapping. Pure logic; no fixture needed (`fixtures_needed` empty). There is no upstream test for `ns(n)` in this file; the Av1DependencyDescriptorHeaderExtensionTest round-trip covers it.

## Open questions

- none
