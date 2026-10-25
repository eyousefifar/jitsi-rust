---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt
lang: kt
loc: 164
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpHeaderTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
---
## Purpose

A name-only class. It is a companion object of static helpers that read and write the fixed RTP header fields (RFC 3550 section 5.1) inside a byte array at an offset. No instances exist. `RtpPacket` exposes these helpers as properties; other code calls them directly on raw buffers.

## In the system

`RtpPacket` uses every getter and most setters (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:64-132). `RedPacketParser` uses `setCsrcCount` and `setHasExtensions` to rebuild redundancy-block headers (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt:75-76). `RtpParser` reads the payload type straight from the raw, still-untyped packet buffer, before any `RtpPacket` exists (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:38). That raw pre-parse use is the reason the class exists as statics over a buffer rather than methods on a parsed object.

## Behavior notes

1. Fixed header is 12 bytes; CSRCs start at offset 12; the extension block header is 4 bytes; expected version is 2 (RtpHeader.kt:55-60). The getters never check the version.
2. Getters/setters are bit surgery on bytes 0 and 1: version (bits 0-1 of byte 0), padding (0x20), extension (0x10), CSRC count (0x0F), marker (0x80 of byte 1), payload type (0x7F of byte 1, so values above 127 are unrepresentable) (RtpHeader.kt:62-101).
3. Sequence number, timestamp, and SSRC read/write big-endian 16/32-bit words at fixed offsets 2, 4, 8 (RtpHeader.kt:103-116).
4. `getCsrcs` allocates a list per call; `setCsrcs` writes the CSRC words and updates the count field, and assumes room already exists (RtpHeader.kt:118-132).
5. `getTotalLength` = 12 + 4*CSRC count + (extension block length when the X bit is set). The extension length comes from `HeaderExtensionHelpers.getExtensionsTotalLength`, which reads the block's 16-bit length field in 4-byte units (RtpHeader.kt:140-151; header_extensions/HeaderExtensionHelpers.kt:124-125).
6. `getExtensionsProfileType` returns the raw 16-bit "defined by profile" word, or -1 when the X bit is clear (RtpHeader.kt:157-162). Values 0xC0DE/0xC2DE signal cryptex-encrypted extensions downstream (RtpParser.kt:70-72).
7. All helpers trust the caller's offset bounds. There is no length validation anywhere in this class — `RtpHeader.kt` contains no throw/require/check (grep), and in the rtp main tree only `RtpPacket.kt` (the headerLength > length throw, RtpPacket.kt:139-143), `RedPacketParser.kt` and `Av1DependencyDescriptorHeaderExtension.kt` raise guard exceptions.

## Rust design

Port as free functions over `&[u8]` / `&mut [u8]` in the same module as the `RtpPacket` struct (this record and RtpPacket.kt share one Rust module boundary).

- `fn version(buf: &[u8]) -> u8`, `fn set_version(buf: &mut [u8], v: u8)`, and so on, one pair per field. Keep the exact bit masks; they are wire format.
- Rust idiom replaces the checked-bit accessors with `u8::from(flag)` masks; no behavior change.
- Bounds: upstream defers all bounds checking to `RtpPacket` construction (fact 7). In Rust make the getters `fn(buf) -> Option<T>` or debug-assert the minimum 12 bytes and keep the parse-time `Result` at packet construction. Never panic on network input (docs/09#3.3 pre-auth limits discipline).
- `get_csrcs` returns a small fixed array (`[u32; 15]` plus count) or an iterator instead of a heap list; CSRC count is bounded to 15 by the 4-bit field (fact 2).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: one list in `getCsrcs` (RtpHeader.kt:118-121); zero everywhere else. The list is removed in the port.
2. Copies: none; every operation reads or writes 1-4 bytes in place.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: this code runs at least twice per packet (raw PT read in RtpParser.kt:38, then parse into `RtpPacket`). It is a few ALU ops; nothing breaks first.
6. Technique S4 (zero-copy field access) applies; nothing else does.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return CSRCs as an inline array/iterator, not an allocated list | Removes one heap allocation per parse of CSRC-carrying packets | low | The count is capped at 15 by the field width (fact 2); allocation is pure waste (docs/10#5 item 1) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpHeaderTest.kt` (55 kotest assertions over every getter/setter, CSRC lists, and total-length computation). The `rtp/` fixtures named in the RtpPacket record cover the wire shape; no extra fixture needed.

## Open questions

- none
