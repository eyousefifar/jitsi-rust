---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt
lang: kt
loc: 353
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP, VP9 payload descriptor]
rust_crates: [bytes]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
---
## Purpose

`ParsedVideoPacket` for VP9. It exposes frame/picture boundary facts, layer indices, and in-place `pictureId`/`TL0PICIDX` setters for projection rewriting. Its companion `getScalabilityStructure` converts a VP9 scalability structure (in a keyframe's payload descriptor) into an `RtpEncodingDesc` layer graph of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]] entries. Bit parsing delegates to the jitsi-modified VP9 `DePacketizer`; this class caches results and adds the layer-graph synthesis.

## In the system

`VideoParser` constructs it per VP9 packet via `toOtherType(::Vp9Packet)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:89-95, 164). `Vp9Parser` consumes it to maintain layering (Vp9Parser.kt:50-135). The jvb VP9 projection rewrites packets through the setters: `Vp9FrameProjection.rewriteRtp` updates ssrc, seq, timestamp, pictureId, and TL0PICIDX in place, using `hasTL0PICIDX` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt:128-153). `BitrateCalculator` prices packets via `layerIds` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-103). Descriptor bit layout is [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]; picture-id delta math beside the setters is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]].

## Behavior notes

1. Two constructors: raw bytes parse everything; the private one accepts pre-parsed keyframe/boundary/pictureId/TL0PICIDX values, and `clone()` passes them (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt:37-61, 202-212).
2. Upstream TODO: `clone()` still recomputes every probe and layer index not in the constructor list (`hasLayerIndices`, `temporalLayerIndex`, `spatialLayerIndex`, `isFlexibleMode`, ...) (Vp9Packet.kt:152, 91-110, 154-170).
3. `isKeyframe`, `isStartOfFrame`, `isEndOfFrame` read the VP9 payload descriptor (Vp9Packet.kt:63-70). `isEndOfPicture` is the RTP marker bit; the code notes the frame/picture distinction and doubts the override (Vp9Packet.kt:85-89).
4. `meetsRoutingNeeds` is `hasPictureId` only; an inline comment debates whether missing layer indices should also fail routing (Vp9Packet.kt:72-76).
5. `layerIds` is `[RtpLayerDesc.getIndex(0, spatialLayerIndex, temporalLayerIndex)]` when layer indices are present, else the base `VideoRtpPacket.layerIds` (Vp9Packet.kt:78-83; RtpLayerDesc.kt:241-248).
6. `TL0PICIDX` setter writes the descriptor byte in place, skips the write for -1, and always updates the cached value; `hasTL0PICIDX` is derived from the cache (Vp9Packet.kt:112-132).
7. `pictureId` setter writes the extended picture id in place and warns on failure (Vp9Packet.kt:134-150).
8. `effectiveTemporalLayerIndex`/`effectiveSpatialLayerIndex` fall back to 0 when the descriptor has no layer indices (Vp9Packet.kt:160-164).
9. `scalabilityStructureNumSpatial` returns `N_S + 1` from the SS header byte, or -1 when no structure is present (Vp9Packet.kt:175-185).
10. Companion `getScalabilityStructure(buffer, off, len, ssrc, eid, baseFrameRate)`: returns null when the descriptor carries no SS (offset -1) (Vp9Packet.kt:225-262).
11. SS parse: `N_S|Y|G` header byte; `N_S+1` spatial layers; when Y is set, each layer carries a 16-bit width and height, and `min(width, height)` is stored as the height so portrait video is handled (Vp9Packet.kt:263-287).
12. When G is set, the picture-group list gives one descriptor byte per frame: TID in bits 7-5, R (reference count) in bits 3-2; each reference costs one skipped P_DIFF byte. TIDs are counted per value. Without G, one frame at TID 0 is assumed (Vp9Packet.kt:289-311). U and P_DIFF are ignored (Vp9Packet.kt:302).
13. `numTemporal` is the highest TID seen plus 1; the counts are prefix-summed so `tlCounts[t]` becomes the cumulative frames per group up to temporal layer t (Vp9Packet.kt:313-318).
14. Layer graph: for each (s, t), a same-spatial layer t-1 is a hard dependency; a layer (s-1, t) is a soft dependency, because K-SVC makes spatial dependencies optional (Vp9Packet.kt:320-332).
15. Layer frame rate is `baseFrameRate * tlCounts[t] / groupSize` when G is set, else `NO_FRAME_RATE`; the result is one `RtpEncodingDesc(ssrc, layers, eid)` (Vp9Packet.kt:338-350).
16. `payloadVerification` hashes the payload after subtracting the descriptor size (Vp9Packet.kt:190-198).

## Rust design

`struct Vp9Packet { rtp: RtpPacketView, desc: Vp9Descriptor }` with `Vp9Descriptor` parsed in one scan: picture id, tid, sid, TL0PICIDX, flags (flexible, SS present, inter-layer dependency, boundaries). Setters write through the borrowed buffer view in place (docs/10 S4); `-1` sentinel fields become `Option<u8>`/`Option<u16>`. `clone` copies the descriptor by value, deleting the recompute TODO (fact 2). The scalability-structure decoder becomes a free function `vp9_scalability_structure(bytes, ssrc, eid, base_frame_rate) -> Option<RtpEncodingDesc>` that writes `VpxRtpLayerDesc` entries into a caller-owned slab; its exact byte-walk (facts 11-13), the min(w,h) portrait rule, and the dependency graph rules (facts 14-15) are wire-visible and must match bit for bit. Malformed structures (offset past payload) return `None` rather than panicking; upstream relies on the `VideoParser` catch-and-drop (VideoParser.kt:130-137). DePacketizer semantics are ported with [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]; this record does not re-derive them.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet — `layerIds` heap-allocates a one-element list per access (fact 5) and every probe re-scans the descriptor; copies — none, setters edit in place (facts 6-7); locks/syscalls — none; at 10x — descriptor rescans and the per-clone reparse (fact 2) dominate; the SS decoder runs only on keyframes.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass descriptor parse cached in the struct; probes read fields | Removes ~10 redundant byte-scans per packet; removes the clone recompute entirely | low | Every property walks the same optional-descriptor bytes today (Vp9Packet.kt:91-170); one linear pass is the minimum (docs/10#5 item 1) |
| `layerIds` returns a stack array | Removes one allocation per packet on the bitrate path | low | Fixed at one element (Vp9Packet.kt:78-83) (docs/10#2 S1) |
| SS decoder writes into a caller-owned layer slab | Removes per-keyframe Vec/box churn in layer construction | low | Keyframes are frequent enough to matter at 100+ endpoints; slab reuse is standard pool discipline (docs/10#2 S1) |

## Tests and fixtures

`Vp9PacketTest.kt` is the acceptance gate: 19 hex sample packets captured from Chrome VP9 calls cover 7/15-bit picture ids, layer indices, TL0PICIDX, flexible mode, switching-up points, inter-layer dependency, end-of-frame/picture, and two full scalability structures (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:90-780, data class at 30-89). Port it wholesale; use those payloads as `rtp/` fixtures (they are the port vectors the [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]] record flagged). Add `VideoBitrateCalculatorTest.kt` (VP9 layer pricing) and `Vp9AdaptiveSourceProjectionTest.kt` (setter rewrite, facts 6-7). Risk high: the fixture set and the 19-vector suite (one template sample is commented out at Vp9PacketTest.kt:773) is the review gate.

## Open questions

1. Whether `meetsRoutingNeeds` should also require layer indices (upstream's own question, Vp9Packet.kt:72-76); keep upstream behavior unless a capture proves it wrong. blocked: needs stock Chrome VP9 simulcast/SVC wire captures under analysis/fixtures/ to see whether Chrome ever sends picture IDs without layer indices; no such capture exists.
2. Whether any client emits a scalability structure with R > 0 P_DIFFs that the parser must skip correctly under truncation (fact 12); the 21 vectors include SS samples. blocked: needs a fuzz-corpus extension with R > 0 P-DIFF truncation vectors (libwebrtc's vp9 tests are not cloned) — no capture or corpus covers it.
