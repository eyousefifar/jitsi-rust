---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java
lang: java
loc: 595
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt", "jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt]]"
---
## Purpose

Static bit-level parser for the VP8 RTP payload descriptor and payload header (RFC 7741). It reads and writes the descriptor fields in place: picture ID, TL0PICIDX, temporal layer index, start-of-partition bit. It also detects keyframes and reads the frame height out of a keyframe payload header. It is the parse-only codec knowledge the bridge needs for VP8 simulcast routing and rewriting (R-mx-002, R-mx-007; docs/02-media-plane.md#3.5).

## In the system

`VideoParser`, a node of the receive pipeline (docs/02-media-plane.md#4.1, position "VideoParser"), re-types each VP8 packet to `Vp8Packet` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:81-87). `Vp8Packet` calls this class eagerly for every field at construction (Vp8Packet.kt:62-119) and caches the results so clones do not reparse (Vp8Packet.kt:154-164). `Vp8Parser` consumes those cached fields to update layer descriptions and warn on unrouteable variants (Vp8Parser.kt:43-66). `Vp8Utils` wraps the same calls for height/spatial-index helpers (Vp8Utils.kt:35-92). Downstream, the jvb VP8 projection and quality filter use `Vp8Packet.isKeyframe`, temporal layer, and picture ID for accept decisions and rewriting (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java:285). docs/07-rust-port-architecture.md#3.3 marks these codec context parsers "hand port; highest fidelity risk" (docs/07-rust-port-architecture.md:80).

## Behavior notes

Descriptor layout (first byte: X 0x80, N 0x20, S 0x10, PID bits 0-2; X byte: I 0x80, L 0x40, T 0x20, K 0x10; I byte: M 0x80 plus 7- or 15-bit picture ID; optional TL0PICIDX byte; optional T/K byte carries TID in its top 2 bits) is fixed by RFC 7741 and mirrored in the constants at jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java:66-111.

1. `isKeyFrame(buf,off,len)` requires a valid buffer, the start-of-frame condition, then reads the payload header: its bit 0 (0x01) is the inverse key frame flag, so 0 means keyframe. The header sits at `off + descriptorSize` (DePacketizer.java:41-60, 551-557).
2. `getSize` returns the descriptor length, 1 to 6, by walking X, then I (plus M), L, and T|K bits; it returns -1 when the buffer args are invalid (DePacketizer.java:243-264).
3. `getTemporalLayerIndex` returns the TID from the top 2 bits of the last descriptor byte, or -1 when X or T is absent or the walk overruns (DePacketizer.java:134-153). `setTemporalLayerIndex` throws `IllegalArgumentException` outside 0..3 and writes `(tid << 6) | low 6 bits` in place (DePacketizer.java:164-190).
4. `getPictureId` returns a 7-bit or, when M is set, 15-bit picture ID, else -1 (DePacketizer.java:316-338). `setExtendedPictureId` writes `0x80 | (val >> 8) & 0x7F` and `val & 0xFF` at descriptor bytes 3 and 4; it fails (returns false) when the extended field is absent (DePacketizer.java:350-362).
5. `getTL0PICIDX` reads the L byte located by `getLByteOffset` (2, plus 1 for I, plus 1 more for M); `setTL0PICIDX` writes that byte in place; both return -1/false when absent (DePacketizer.java:374-385, 486-528).
6. `isStartOfPartition` tests the S bit (DePacketizer.java:411-414); `isStartOfFrame` additionally requires partition ID 0, where PID is `buf[off] & 0x07` (DePacketizer.java:441-459). `setStartOfPartition` flips the S bit in place (DePacketizer.java:424-427).
7. `isReference` returns true when the N bit is 0 (DePacketizer.java:471-474).
8. `VP8PayloadHeader.setKeyFrame` writes the inverse flag in place (DePacketizer.java:563-566). `VP8KeyframeHeader.getHeight` reads the 14-bit height from keyframe header bytes 5-6, mask 0x3fff (DePacketizer.java:576-593); callers pass `payloadOffset + descriptorSize + 3` (Vp8Utils.kt:65-68).
9. `VP8PayloadDescriptor.create(startOfPartition)` builds a minimal 1-byte descriptor (0x10 or 0x00); no main-tree caller (verified by grep); it exists for packet synthesis (DePacketizer.java:205-210).
10. End of a VP8 frame is the RTP marker bit, not a payload field (Vp8Packet.kt:68-70). Routing requires picture ID and temporal layer index to be present (Vp8Packet.kt:72).
11. Readers return -1 instead of throwing on missing fields, but `getSize` can read past the packet when X is set with a truncated body; such packets die in `VideoParser`'s per-packet catch-and-drop (VideoParser.kt:130-137).

## Rust design

Port as a pure `bridge::rtp::codec::vp8` module. No async, no I/O, no locks.

- One parse function replaces the many static readers: `fn parse(buf: &[u8]) -> Option<Vp8Desc>` returns a stack struct `{ size, start_of_partition, partition_id, picture_id: Option<u16>, tl0_pic_idx: Option<u8>, tid: Option<u8>, non_reference }`. `Option` replaces the -1 sentinels. This is the one deliberate API change; the bit semantics are identical.
- Writers keep upstream's zero-copy discipline: `set_extended_picture_id(buf: &mut [u8], val: u16) -> bool`, `set_tl0_pic_idx`, `set_temporal_layer_index`, `set_start_of_partition` edit bytes in place inside the pool buffer (docs/10-performance-playbook.md#2 S4). Upstream already writes in place (facts 3-6); the port must not copy.
- `is_keyframe(desc, buf)` = `desc.is_start_of_frame() && payload_header_bit0(buf, desc.size) == 0` (fact 1). `keyframe_height(buf, desc)` reads bytes 5-6 after the 3-byte payload header (fact 8).
- Error handling: all fallible reads return `Option`/`bool`; no panics on the packet path. The pipeline node drops the packet on `None`, matching fact 11's catch-and-drop without exception cost.
- `Vp8Packet` (record [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]) becomes a struct holding the parsed `Vp8Desc` by value plus cached `is_keyframe`/`height`, mirroring the clone-with-cache pattern (Vp8Packet.kt:154-164).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet are zero today (static reads); copies are zero (in-place writes); locks and syscalls none; at 10x the cost is ~10 short bit-walks per packet, so branch count, not memory, is the limit.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the descriptor once into a stack struct; replace the ~10 eager static walks in `Vp8Packet` construction (Vp8Packet.kt:62-119) with one walk | Fewer branch mispredicts per video packet; measurable at 100+ endpoints | low | Checklist items 1-2: parse once, reuse a borrowed view (docs/10#2 S4); each upstream call re-walks the same X/I/M/L/T bits |
| Keep all field writers in place on the pool buffer; never rebuild the payload | Zero copies per rewritten packet, as upstream | low | Checklist item 2: projection rewrites picture ID and TL0PICIDX per forwarded packet (R-mx-007); a copy there would multiply at 10x scale |

## Tests and fixtures

No upstream unit test targets this class directly. Port `VideoQualityLayerLookupTest.kt` and `VP8AdaptiveSourceProjectionTest.java` (listed above); both drive `Vp8Packet` parsing end to end, and the projection test also exercises the in-place setters (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java:1109-1118). Fixtures (`rtp/`): hex VP8 payloads covering descriptor variants — no X; X with 7-bit PID; 15-bit PID; L and T set; start/non-start partitions; a keyframe payload header with width/height — taken from those tests' packet builders. Risk medium per docs/07 fidelity note, so fixtures are the review gate.

## Open questions

1. `VP8PayloadDescriptor.create` has no caller; confirm whether padding/probing code paths in jvb synthesize VP8 descriptors at port time. Resolve by grepping `crates/bridge` design notes for VP8 padding synthesis. resolved: ported logic never synthesizes VP8 descriptors: descriptor creation has no caller in the current trees (grep across jvb/jmt) — the Rust port omits it and drops the dead API
2. The T/K byte TID width (2 bits, values 0-3) versus the thrown 0..3 bound: no packet with TID > 3 can exist; the Rust port should encode TID as `u8` with a debug assert. Unverified against real encoders. resolved: TID cannot exceed 3 in a 2-bit field: encode as u8 with a debug_assert in the port, as the record proposes
