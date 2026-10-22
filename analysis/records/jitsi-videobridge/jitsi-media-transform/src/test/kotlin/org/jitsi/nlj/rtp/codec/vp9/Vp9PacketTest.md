---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt
lang: kt
loc: 862
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-007]
touchpoints: [RTP, VP9 payload descriptor]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/vp9-packets.hex"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp9/DePacketizer.java]]"
---

## Purpose

Acceptance test for `Vp9Packet`: 17 captured VP9 packets (Chrome 81 K-SVC, window capture, Firefox 75/77, Chrome 91 flexible mode, mobile portrait) checked field by field against expected descriptor values, scalability structure, and descriptor byte size.

## In the system

Acceptance check for the `Vp9Packet` record and the VP9 `DePacketizer`. These vectors are the single source of truth for the VP9 payload descriptor bit layout (docs/04 media section); the same packets back the VP9 projection tests in jvb.

## Behavior notes

1. Each vector pins the full descriptor flag set: start/end of frame, end of picture, keyframe, inter-picture predicted, pictureId (with extended 16-bit form), upper-level reference, tid/sid presence, TL0PICIDX, switching-up point, and inter-layer dependency (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:793-828).
2. Packets with an SS block decode to a scalability structure: primary SSRC plus a `VpxRtpLayerDesc` table of (tid, sid, height, frameRate) — 9 layers for K-SVC 3x3, 1 layer for single-stream captures; flexible-mode and no-SS packets must report `hasScalabilityStructure == false` and a null structure (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:153-167, 497-502, 680-687, 761-766, 829-852).
3. Every vector cross-checks the descriptor size through `DePacketizer.VP9PayloadDescriptor.getSize` (expected 3, 5, 9, 11, 20, or 27 bytes depending on options), pinning the byte-walk independently of field parsing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:854-856).
4. The portrait mobile-capture vector exercises the SS width/height swap rule (frame is 180x320; layer height expectation follows the min-dimension rule) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt:723-767).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::vp9::tests` behind the `Vp9Packet` port. Extract the 17 vectors into a shared fixture file `fixtures/rtp/vp9-packets.hex` with expected values in a table, since 862 lines of inline hex will not fit a test module readably. The field table, the SS-to-layer-table decode, and `descriptor_size()` must match exactly.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `Vp9Packet` record's `tests_to_port`. Vector extracts worth porting: all 17 hex packets with their expected tuples; key anchors are the 27-byte K-SVC keyframe descriptor (lines 94-138), the Chrome 91 flexible-mode 1-reference packet (lines 691-719), and the portrait packet (lines 723-746). Fixture `rtp/vp9-packets.hex` must exist before the port passes.

## Open questions

none
