---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt
lang: kt
loc: 622
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 3
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt", "rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
---
## Purpose

The base RTP packet type of the `rtp` wire-model library. It is a zero-copy view over one byte array: parse reads header fields in place, and every setter writes the buffer directly. It also owns all RTP header-extension manipulation: read, add, remove, and re-encode into the buffer. Most of the bridge's packet classes subclass it and keep this machinery.

## In the system

`Packet` (buffer, offset, length) is the root; it defines the 20-byte tail reserve for the SRTP auth tag and the pooled `cloneBuffer` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:51-68). Every media-plane packet subclasses `RtpPacket` and overrides `clone` so the clone keeps its type: `VideoRtpPacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt:38-43), `AudioRtpPacket`, `RedAudioRtpPacket`, `RtxPacket`, `Av1DDPacket`. `RtpParser` re-types a parsed packet with `Packet.toOtherType`, which just re-wraps the same buffer, no copy (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:46-69). Outgoing nodes mutate extensions through this class: `HeaderExtEncoder` calls `encodeHeaderExtensions` once per packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt), and `TccSeqNumTagger`/`MidStamper` add extensions and rely on the same encode (TccSeqNumTagger.kt:41-56, MidStamper.kt:56-60). Wave-3/5 records (the `PaddingTermination` node and the projection contexts) cite this file as their packet base.

## Behavior notes

1. Header fields delegate to static `RtpHeader` helpers that read or write the buffer in place (RtpPacket.kt:64-81). Only the four hot fields (PT, seq, timestamp, SSRC) are cached at construction; their setters write through only when the value differs (RtpPacket.kt:83-126).
2. Construction computes `headerLength` once via `RtpHeader.getTotalLength` and throws `IllegalArgumentException` when the header is longer than the packet (RtpPacket.kt:137-143). `payloadLength` and `payloadOffset` derive from it (RtpPacket.kt:145-149).
3. `paddingSize` reads the last byte when the P bit is set; the setter writes that byte and toggles the P bit (RtpPacket.kt:151-168).
4. Two extension worlds. Encoded extensions are read lazily out of the buffer by a reusable iterator; pending extensions live in a list created on the first mutation, seeded by copying the encoded ones (RtpPacket.kt:191-247). Lookups prefer pending, else scan encoded (RtpPacket.kt:222-231).
5. Mutators (`removeHeaderExtension`, `removeHeaderExtensionsExcept`, `addHeaderExtension`) touch only the pending list. `addHeaderExtension` requires id 1..255 and data length 0..255 and returns an unfilled slot (RtpPacket.kt:252-293).
6. `encodeHeaderExtensions` is a no-op without pending extensions (RtpPacket.kt:306-307). It picks the one-byte (0xBEDE) profile unless some pending id is >= 15 or some length is 0 or > 16, then the two-byte (0x1000) profile (RtpPacket.kt:295-304; header_extensions/HeaderExtensionHelpers.kt:56-98).
7. The encode grows the header in place when possible. Layout is [A: unused | B: header+extensions | C: payload | D: unused]. If region A covers the growth the payload stays put; else the payload shifts right into D; only a too-small buffer allocates a pooled one, and the old buffer returns to the pool (RtpPacket.kt:311-363, 388-393). `BYTES_TO_LEAVE_AT_START_OF_PACKET = 10` exists exactly so this shift-left encode stays allocation-free (RtpPacket.kt:608-621).
8. Encode writes the 4-byte extension block header (profile word and length in 4-byte units), each extension, then zero padding to a 32-bit boundary (RtpPacket.kt:370-386; padding math in util/RtpUtils.kt:37-43).
9. `clone` copies the buffer into a fresh pooled array with 10 bytes of headroom and calls `postClone`, which copies the pending list shallowly, so clones share `PendingHeaderExtension` objects (RtpPacket.kt:405-415). This sharing is why `AudioLevelHeaderExtension.addToPacket` encodes immediately instead of leaving extensions pending (header_extensions/AudioLevelHeaderExtension.kt:60-72).
10. The encoded iterator skips zero padding bytes between extensions and treats a parsed length larger than the remaining block as end-of-iteration (RtpPacket.kt:534-547, 566-574). Unknown profile types give a null parser and count as no extensions (RtpPacket.kt:580-591; HeaderExtensionHelpers.kt:127-135).

## Rust design

One owning struct, no class hierarchy:

- `struct RtpPacket { buf: BytesMut, offset: usize, len: usize, header_len: usize, pt: u8, seq: u16, ts: u32, ssrc: u32 }`. The four cached fields are the port of fact 1; getters return fields, setters write through into `buf` only on change. Header field codecs stay free functions over `&[u8]` in a `rtp_header` module (port of RtpHeader.kt).
- Retyping: replace the Kotlin subclass + `clone` chain with codec state carried beside the packet (`PacketInfo` holds the `RtpPacket` plus an enum of parsed views: `Audio`, `Video`, `Red`, `Av1Dd`, ...). This removes per-type clone overrides while keeping one buffer per packet, per docs/07-rust-port-architecture.md#3.3 pure-logic porting. `clone` becomes `BytesMut::split_off`-free full copy with `+10` headroom and `+20` tail reserve (Packet.kt:51-68).
- Parse returns `Result<RtpPacket, RtpParseError>`; the pipeline drops failed packets exactly like RtpParser.kt:52-54, 59-62.
- Extension API: `get_header_extension(id) -> Option<HeaderView>` borrows from `buf`; mutation moves to a `pending: Vec<PendingExt>` (empty by default, allocated on first mutation) and `encode_header_extensions(&mut self)` ports facts 6-8 including the in-place A/D shift using `BytesMut` spare capacity. Port the immediate-encode rule of fact 9 wherever a packet can be cloned after extension mutation.
- Pools: wrap the upstream `BufferPool` discipline in a `bytes`-compatible pool or rely on allocator reuse; docs/10#2 S1. The 10-byte front and 20-byte tail reserves are wire-visible only through behavior (no reallocation on ext/SRTP growth), so keep them.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero on the parse path. Encode allocates only when the buffer truly must grow (fact 7). Clone allocates one pooled buffer. Port keeps all three properties.
2. Copies: none for parse; one optional payload shift inside the same buffer for encode; one for clone. Nothing further to remove.
3. Locks: none in the class. Packets cross threads through bounded per-endpoint channels (R-mx-006), never shared.
4. Syscalls: none.
5. At 10x scale: per-packet cost is a few field reads plus optional in-place header rewrite. First to break would be pool churn if callers drop the headroom discipline; the port should assert reserves.
6. Techniques applied: S1 (pool + reserves), S4 (zero-copy header rewrite). Others do not apply: no I/O, no crypto, no timers here.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the cached PT/seq/ts/SSRC fields as struct fields | Removes 4 buffer re-reads per packet access; the buffer is read once at parse | low | Upstream comment says these are the hottest accesses (RtpPacket.kt:83-86); docs/10#5 item 1 |
| Port encode's in-place A/D shift with `BytesMut` spare capacity | No allocation and no extra copy on the common outgoing path | medium | Header growth by ext stamping happens per forwarded packet (TccSeqNumTagger.kt:41-56); docs/10#2 S1/S4 |
| Borrow-based encoded-extension iterator (no per-extension objects) | Zero heap per scan; upstream already reuses one iterator object | low | Several nodes scan extensions per packet (VideoParser, VlaReaderNode.kt:58-62); docs/10#5 item 1 |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt` wholesale (312 kotest assertions; construction, field access, CSRCs, padding, extension add/remove/encode for one- and two-byte profiles, clone semantics). Fixture `rtp/`: at least one captured packet each with no extensions, one-byte extensions, two-byte extensions, and padding, used to golden-test parse and re-encode byte-for-byte. Required because risk is high (docs/11#3.1 rule 4).

## Open questions

- `Conference.java` in jvb also constructs packets (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java, grep hit). Whether that path needs the clone/retype semantics outside jitsi-media-transform resolves when the Conference record lands; assume pipeline-only for now.
