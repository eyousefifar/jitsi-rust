---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt
lang: kt
loc: 136
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP, RTP header extension (one-byte, two-byte)]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
---

## Purpose

Defines the two RTP header-extension block formats the bridge understands — RFC 8285 one-byte (0xBEDE) and two-byte (0x1000) — as parser objects (`OneByteHeaderExtensionParser`, `TwoByteHeaderExtensionParser`) plus a helper companion for block-level reads. `RtpPacket`'s entire extension layer selects between these two implementations.

## In the system

`RtpPacket` asks `getHeaderExtensionParser(extensionsProfileType)` for the codec to iterate, size, read, and write extensions (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:173-174, 295-304). `RtpHeader` uses `getExtensionsTotalLength` and `getExtensionsProfileType` to compute header length (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt:140-162). The outgoing `HeaderExtEncoder` node triggers the encode path that this file's write functions implement (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt), and `HeaderExtStripper` removes extensions before forwarding (HeaderExtStripper.kt). The upstream comment notes a null parser result means cryptex-encrypted (0xC0DE/0xC2DE) or proprietary extensions (HeaderExtensionHelpers.kt:127-132).

## Behavior notes

1. One-byte format: block label 0xBEDE; each element is 1 byte, id = high nibble (1..14), data length = low nibble + 1 (1..16). `writeIdAndLength` requires those ranges (HeaderExtensionHelpers.kt:56-74).
2. Two-byte format: block label 0x1000 matched against the profile word masked with 0xFFF0, so any low 4 bits (appbits) still match; element is 2 bytes, id 1..255 and length 0..255, length byte written raw including 0 (HeaderExtensionHelpers.kt:76-98).
3. Both parsers report `minimumExtSizeBytes = 2`, so the iterator stops on a trailing single byte (HeaderExtensionHelpers.kt:60, 82; used by RtpPacket.kt:566-574).
4. `getEntireLengthBytes` = data length + per-element header size; data length is read from the element itself (HeaderExtensionHelpers.kt:47-53).
5. `getExtensionsTotalLength` = 4 + (16-bit length field) * 4, counted from the block header start (HeaderExtensionHelpers.kt:124-125).
6. `getHeaderExtensionParser` returns null for unrecognized profile words, including the -1 that `RtpHeader` returns when the X bit is clear (HeaderExtensionHelpers.kt:133-135; RtpHeader.kt:157-162). `RtpPacket.reset` treats null as "no extensions" (RtpPacket.kt:580-591).
7. The parser registry is a two-element array scanned with `firstOrNull` (HeaderExtensionHelpers.kt:100, 133-135).

## Rust design

`enum ExtFormat { OneByte, TwoByte }` with a `trait`-free design: two impl blocks exposing `id(buf)`, `data_len(buf)`, `write_id_and_len(buf, id, len) -> Result`, `const EXT_HEADER_SIZE`, `const MIN_EXT_SIZE`. Select with `fn ext_format(profile: u16) -> Option<ExtFormat>` mirroring fact 6. The 0xFFF0 mask of fact 2 must be kept: `appbits` in the two-byte profile are legal on the wire. Encode-side range checks (fact 1, 2) become `Result` errors consumed by `RtpPacket::encode_header_extensions`; the picker that upstream keeps in RtpPacket.kt:295-304 belongs there, using this module's format capabilities. Keep the cryptex note as a doc comment; recognition of 0xC0DE/0xC2DE for `originalHadCryptex` lives in RtpParser.kt:70-72, not here.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero. 2. Copies: zero. 3. Locks: none (upstream objects are stateless singletons). 4. Syscalls: none.
5. At 10x scale: two comparisons per packet to pick the format, plus per-element byte reads. Nothing breaks first.
6. Technique: none applies; static dispatch replaces the virtual calls.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `enum` with `match` instead of trait objects for the two parsers | Devirtualizes per-element access on the extension scan path | low | Two closed variants known at compile time; docs/10#5 item 1 |

## Tests and fixtures

Covered through `RtpPacketTest.kt` (extension encode/iterate for both formats, RtpPacket.kt path) and the `rtp/` fixtures from the RtpPacket record. No separate upstream test file exists for this class; add unit vectors for the 0xFFF0 appbits match (fact 2) and the minimum-size stop (fact 3).

## Open questions

- none
