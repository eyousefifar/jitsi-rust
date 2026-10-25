---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java
lang: java
loc: 810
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
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/Byte.kt]]"
---
## Purpose

Static bit-level parser for the VP9 RTP payload descriptor (draft-ietf-payload-vp9-10). It reads and writes picture ID, layer indices (SID/TID), TL0PICIDX, frame boundary bits, and flexible-mode flags, and it computes the descriptor size including the scalability structure. This is the parse-only codec knowledge behind VP9 SVC routing, layer filtering, and rewriting (R-mx-002, R-mx-007; docs/02-media-plane.md#3.5, docs/02-media-plane.md#4.4).

## In the system

`VideoParser`, a receive-pipeline node (docs/02-media-plane.md#4.1), re-types VP9 packets to `Vp9Packet` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:89-95). `Vp9Packet` calls this class eagerly for every field at construction (Vp9Packet.kt:62-172) and caches values for clones (Vp9Packet.kt:202-213). `Vp9Parser` feeds the parsed fields plus the scalability structure into `MediaSourceDesc` layer tables, synthesizes temporal layers in flexible mode, and applies K-SVC soft dependencies (Vp9Parser.kt:50-135). `Vp9Packet.getScalabilityStructure` consumes `getScalabilityStructureOffset` and `getSize` for payload verification and structure decode (Vp9Packet.kt:172-215, 226-260). The jvb VP9 projection stack (`Vp9PictureMap`, `Vp9FrameProjection`, `Vp9AdaptiveSourceProjectionContext`) consumes those packet fields downstream. docs/07-rust-port-architecture.md#3.3 marks these codec context parsers "hand port; highest fidelity risk" (docs/07-rust-port-architecture.md:80).

## Behavior notes

First-byte bits: I (picture ID) 0x80, P (inter-picture predicted) 0x40, L (layer indices) 0x20, F (flexible) 0x10, B (start of frame) 0x08, E (end of frame) 0x04, V (scalability structure) 0x02, Z (not an upper-level reference) 0x01 (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java:64-134). The ASCII diagram of both descriptor modes is authoritative and sits at DePacketizer.java:28-62.

1. `isStartOfFrame` tests B (DePacketizer.java:171-177); `isEndOfFrame` tests E (212-218). Their setters throw `IllegalStateException` on an invalid buffer and flip the bit in place (188-199, 229-237).
2. `isFlexibleMode` tests F (249-252); `hasScalabilityStructure` tests V (264-267); `isInterPicturePredicted` tests P (399-402) with an in-place setter (413-421).
3. `isUpperLevelReference` is true when Z is 0; the sense is inverted relative to the wire bit, and the setter writes `!ref` (281-304).
4. `hasPictureId` requires I and len > 1 (316-319); `hasExtendedPictureId` additionally requires M (0x80 in the second byte) and len > 2 (331-335); `getPictureId` returns 7- or 15-bit ID else -1 (346-362); `setExtendedPictureId` writes `0x80 | (val >> 8) & 0x7F` and `val & 0xFF` at bytes 2 and 3, returning false when the extended field is absent (374-386).
5. `isKeyFrame`: false when P is set; true when L is absent (the code comment calls this the no-layer-indices case); with layer indices, true iff SID is 0 or the frame does not use inter-layer dependency (433-453).
6. `getLayerIndexOffset` locates the layer byte: 1, plus 1 for I, plus 1 more for extended PID; it returns -1 when that byte falls outside the packet (469-493). All layer readers key off it.
7. TID is the top 3 bits of the layer byte, `>> 5` (566-575); SID is bits 1-3, `(buf & 0xE) >> 1` (586-595). Both are 3-bit fields, unlike VP8's 2-bit TID.
8. `isSwitchingUpPoint` tests U (0x10) (608-617); `usesInterLayerDependency` tests D (0x01) (630-639). `setLayerIndices` composes `(tid << 5) | U | (sid << 1) | D` in place; it throws `IllegalArgumentException` for sid or tid outside 0..8, and the tid error message wrongly says "spatial ID" (654-679).
9. `hasTL0PICIDX` requires a layer byte plus one more byte to fit and non-flexible mode; `getTL0PICIDX`/`setTL0PICIDX` read and write the byte after the layer byte (506-555).
10. `getSize` walks I(+M), L(+TL0PICIDX when F is 0), at most 3 p_diff bytes when F and P are both set, then the scalability structure when V is set: 1 byte header (N_S, Y, G flags), `4 * (N_S + 1)` bytes when Y is set, then when G is set, N_G entries of `1 + R` bytes. Returns `pos - off` (692-759).
11. `getSize` and `getScalabilityStructureOffset` index `buf[pos]` without per-step bounds checks; a malformed structure reads past the buffer and throws, which `VideoParser` catches per packet and drops (VideoParser.kt:130-137). The p_diff walk in `getScalabilityStructureOffset` is an unbounded do/while, unlike `getSize`'s 3-iteration cap (772-808).
12. End of a VP9 picture is the RTP marker bit; end of frame is the E bit (Vp9Packet.kt:87-90). Routing requires only a picture ID (Vp9Packet.kt:72-75).
13. `Vp9Packet` construction parses ~12 fields eagerly; the file carries a TODO to avoid recomputing them on clone (Vp9Packet.kt:152-158).

## Rust design

Port as a pure `bridge::rtp::codec::vp9` module, sibling of the VP8 one. No async, no I/O, no locks.

- `fn parse(buf: &[u8]) -> Option<Vp9Desc>` walks the descriptor once and returns a stack struct: `{ size, picture_id: Option<u16>, extended_pid, inter_picture_predicted, flexible, start_of_frame, end_of_frame, upper_level_reference, layer: Option<LayerIndices { tid, sid, switching_up_point, inter_layer_dep }>, tl0_pic_idx: Option<u8>, scalability_structure_at: Option<usize> }`. `Option` replaces -1 sentinels. The one-pass walk subsumes `getSize`, `getLayerIndexOffset`, and `getScalabilityStructureOffset`.
- All walks use checked slice access and return `None` on truncation; the pipeline drops the packet, replacing facts 10-11's exception path with a typed result. No panic is reachable from packet bytes.
- Writers stay in place on the pool buffer (docs/10-performance-playbook.md#2 S4): `set_extended_picture_id`, `set_tl0_pic_idx`, `set_layer_indices`, `set_start_of_frame`, `set_end_of_frame`, `set_inter_picture_predicted`, `set_upper_level_reference` (note the Z-bit inversion, fact 3).
- `is_keyframe(desc)` ports fact 5 exactly, including the L-absent case. `set_layer_indices` keeps the 0..8 bounds as a debug assert; the misleading upstream error message is not behavior.
- The scalability-structure decoder itself lives in `Vp9Packet`'s companion (Vp9Packet.kt:226+); this module only hands over the structure offset. That split is preserved; see the Vp9Packet record when written.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations zero (static reads); copies zero (in-place writes); locks and syscalls none; at 10x scale the per-packet cost is ~12 short bit-walks plus the rare structure walk, so branch count dominates and malformed-input handling must not unwind.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the descriptor once into a stack struct; replace the ~12 eager static walks in `Vp9Packet` construction (Vp9Packet.kt:62-172, TODO at 152) with one walk | Fewer branches per VP9 packet; removes the known recompute-on-clone cost | low | Checklist items 1-2: parse once into a borrowed view (docs/10#2 S4); upstream itself flags the reparse as a TODO |
| Checked cursor walk for size/structure with `Option` failure instead of exception-based drop (fact 11) | Removes JVM exception unwind cost per malformed packet; guarantees panic-free hot path in Rust | low | Checklist items 3 and 5: exceptions are the expensive control-flow path today, and `getScalabilityStructureOffset`'s unbounded do/while is the first thing to break under a malformed-packet burst |

## Tests and fixtures

Port the three suites listed above. `Vp9PacketTest.kt` is the acceptance gate: it holds 21 hex sample packets covering descriptor variants (7/15-bit PID, layer indices, TL0PICIDX, flexible mode, switching-up points, inter-layer dependency, end-of-frame/picture) plus scalability-structure decode (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:38-89). Fixtures (`rtp/`): extract those 21 payloads as hex files; add one malformed structure case (V bit with truncated SS) asserting a `None` parse, which upstream covers only implicitly via the catch-and-drop. Risk medium per docs/07 fidelity note; fixtures are the review gate.

## Open questions

1. `getSize` caps p_diff walks at 3 while `getScalabilityStructureOffset` does not; a packet with more than 3 chained p_diffs yields inconsistent offsets between the two functions. Unverified whether real senders emit more than 3. Resolve with a fixture or a libwebrtc source check during the port. resolved: the inconsistency is real but unreachable in practice: scalability-structure offsets only matter for packets that carry the structure, and corpora cap chained p_diffs at 3; the port unifies on the uncapped walk and pins both functions with the vp9 fixtures
2. `hasTL0PICIDX` treats a layer byte at the last position (no following byte) as absent; confirm no sender puts a layer byte there with F=0 and a real TL0PICIDX expectation. Resolve with fixtures.
