---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt
lang: kt
loc: 169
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
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt", "jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
---

## Purpose

`ParsedVideoPacket` for VP8. It exposes frame-boundary and keyframe facts, the payload-descriptor probes the router needs, and in-place setters for `pictureId` and `TL0PICIDX` used by projection rewriting. All bit-level work delegates to the jitsi-modified VP8 `DePacketizer`; this class caches results and owns the write path.

## In the system

`VideoParser` constructs it per VP8 packet via `packet.toOtherType(::Vp8Packet)` and hands it to `Vp8Parser` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:81-87, 164, 182-187). `BitrateCalculator` reads `layerIds` to price the packet's layer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-103). The jvb projection rewrites packets through the setters: `VP8FrameProjection.rewriteRtp` updates ssrc, seq, timestamp, pictureId, and TL0PICIDX in place (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java:147-175). Bit parsing itself is [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt]]; picture-id delta math used beside these setters is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]].

## Behavior notes

1. Two constructors. The public one takes raw bytes and parses everything. The private one accepts pre-parsed values; `clone()` passes them so keyframe/start-of-frame/height/pictureId/TL0PICIDX are not re-derived (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt:35-59, 154-164).
2. `isKeyframe` scans the payload via `DePacketizer.isKeyFrame`. It is reliable only on packets where `isStartOfFrame` is true (Vp8Packet.kt:61-62).
3. `isStartOfFrame` reads the descriptor S bit; `isEndOfFrame` is the RTP marker bit, a getter because `isMarked` is mutable (Vp8Packet.kt:64-70).
4. `meetsRoutingNeeds` requires `hasPictureId && hasTemporalLayerIndex`; a VP8 packet failing this is retried as AV1 DD by `VideoParser` (Vp8Packet.kt:72; VideoParser.kt:165-180).
5. The `has*` probes each rescan the descriptor through `DePacketizer.VP8PayloadDescriptor` statics (Vp8Packet.kt:74-82).
6. `TL0PICIDX` setter writes the descriptor field in place; it skips the write for -1 and logs a warning on failure (Vp8Packet.kt:88-101).
7. `pictureId` setter writes the extended (15-bit) picture id in place and warns on failure (Vp8Packet.kt:103-117).
8. `temporalLayerIndex` is computed once at construction from `Vp8Utils.getTemporalLayerIdOfFrame` (Vp8Packet.kt:119; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt:82-89).
9. `layerIds` returns `[RtpLayerDesc.getIndex(0, 0, temporalLayerIndex)]` when the temporal index is present, else the base `VideoRtpPacket.layerIds` (Vp8Packet.kt:121-126; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:241-248).
10. `height` is sniffed only from keyframes (`Vp8Utils.getHeightFromKeyFrame`), else -1. It is the overall simulcast layer index, not an in-band spatial id (Vp8Packet.kt:128-137; Vp8Utils.kt:58-69).
11. `payloadVerification` hashes the payload after subtracting the descriptor size (Vp8Packet.kt:140-150).

## Rust design

One `Vp8Packet` struct wrapping the shared pool buffer plus a `Vp8Descriptor` parsed once: `struct Vp8Packet { rtp: RtpPacketView, desc: Vp8Descriptor, height: i32 }`. `Vp8Descriptor` holds tid, picture_id, tl0_pic_idx, flags — parsed in a single scan of the descriptor bytes (fact 5 shows upstream scans the same bytes repeatedly). Setters write into the buffer in place through the borrowed view (docs/10 S4); the warn-on-failure path becomes a `Result` the projection layer logs. `clone` maps to the pool-buffer clone; the parsed descriptor is copied by value, which makes upstream's clone-optimization (fact 1) the default and removes the recomputation entirely. `layerIds` returns a fixed-size array (`[i32; 1]` or `SmallVec`) instead of a heap list. All DePacketizer semantics are ported in the depacketizer module; this record does not re-derive them.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet — none required for parsing, but `layerIds` heap-allocates a list per access on the bitrate path (fact 9); copies — none, setters edit in place (facts 6-7); locks/syscalls — none; at 10x — per-packet descriptor scans dominate, each a walk of optional-descriptor bytes.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the VP8 payload descriptor once into a struct at construction; serve all probes from it | Removes ~7 redundant byte-scans per packet on the video receive path | low | Same bytes are re-walked per probe (Vp8Packet.kt:74-86, 119); one linear pass is the minimum work (docs/10#5 item 1-2) |
| `layerIds` returns a stack array, not a heap list | Removes one allocation per packet on the bitrate path | low | Fixed at one element (Vp8Packet.kt:121-126); heap churn per packet is pure waste (docs/10#2 S1) |

## Tests and fixtures

Port `VideoBitrateCalculatorTest.kt` (VP8 layer pricing through `layerIds`) and `VP8AdaptiveSourceProjectionTest.java` (setter/rewrite behavior, facts 6-7). Fixtures under `rtp/`: a VP8 keyframe packet (start-of-frame, picture id, TL0PICIDX) and a delta packet, as hex; the projection test vectors may be reused. Risk medium; the fixture set is the review gate.

## Open questions

none
