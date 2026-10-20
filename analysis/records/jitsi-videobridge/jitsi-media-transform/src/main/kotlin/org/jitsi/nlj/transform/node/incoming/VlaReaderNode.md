---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt
lang: kt
kind: source
loc: 117
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
---

## Purpose

Reads the Video Layers Allocation (VLA) RTP header extension from received video packets and writes the signaled per-layer target bitrates, heights, and frame rates into the endpoint's `MediaSourceDesc` layer descriptions. The allocator later uses those properties.

## In the system

`RtpReceiverImpl` places it last in the video receive path, after the video `BitrateCalculator`, just before the handler termination node (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:256-257). It registers for the VLA extension id with the stream information store and keeps a copy of the current sources from `SetMediaSourcesEvent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt:46-60). It mutates `RtpLayerDesc` fields (`targetBitrate`, `height`, `frameRate`) that layer selection and allocation consume ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]] record). The bit-level extension format lives in the rtp library (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt:30-109).

## Behavior notes

1. The node does nothing until a VLA extension id is negotiated via the store callback (VlaReaderNode.kt:43, 46-51).
2. Packets without the extension are skipped; a parse failure is warned and the packet is skipped, not dropped — the observer cannot drop (VlaReaderNode.kt:62-71).
3. `VlaExtension.parse` decodes streams, spatial layers, per-spatial-layer temporal target bitrates (leb128, kbps), and optional resolution-plus-max-framerate; a 1-byte zero payload is an empty allocation (VlaExtension.kt:30-50, 108-109).
4. Each VLA stream index maps to `sourceDesc.rtpEncodings[streamIdx]` by position; an unknown source writes nothing (VlaReaderNode.kt:73-78).
5. A layer matches when `layer.sid == spatialLayer.id` or `layer.sid == -1` (VP8 simulcast marks all layers sid -1) and `layer.tid == tlIdx`; the match gets `targetBitrate = targetBitrateKbps.kbps` (VlaReaderNode.kt:82-91).
6. Height uses the lesser of signaled width and height, so portrait video is handled; a differing previous height logs an info (VlaReaderNode.kt:92-103).
7. Temporal frame rates presume 2:1 ratios: `frameRate = maxFramerate / 2^(maxTl - tlIdx)` (VlaReaderNode.kt:104-106). `trace` is a no-op (VlaReaderNode.kt:116).

## Rust design

Port as a sync observer stage owning `vla_ext_id: Option<u8>` and `sources: Vec<Arc<MediaSourceDesc>>` (event-replaced). The VLA bit decoder lives in `crates/protocol` with the RTP header-extension types; this node applies the decoded allocation. Layer mutation stays on shared `RtpLayerDesc` state inside the endpoint task; no locks (R-mx-006). Preserve facts 4-7 exactly, including the sid -1 simulcast fallback and the 2:1 frame-rate presumption; the allocator's inputs depend on them. Keep parse failures non-fatal per fact 2. No test exists for this node in `jitsi-media-transform`; the decoder has its own test (see Tests).

## Performance opportunities

None applies as a table. Checklist answers (docs/10-performance-playbook.md#5): allocations occur only when a VLA extension is present (decoder output vectors) — VLA packets are rare, roughly one per frame at most, so the count is off the per-packet hot path; copies, locks, and syscalls are zero; at 10x scale nothing here breaks first. If profiling later shows VLA decode cost, decode into a reusable buffer owned by the node.

## Tests and fixtures

Port the decoder test `rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt` (round-trips and edge cases of the bit format). For this node, add a Rust unit test that applies a parsed allocation to signaled sources and asserts facts 5-7 (target bitrate, min-dimension height, halved frame rates). No wire fixture is required; VLA payloads are constructed in-test.

## Open questions

- Fact 4 maps VLA stream index to `rtpEncodings` position by order. Whether signaled encodings always match VLA stream order is unverified; resolve against `MediaSources` merge ordering (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt:32-52) or a Chrome sender capture.
