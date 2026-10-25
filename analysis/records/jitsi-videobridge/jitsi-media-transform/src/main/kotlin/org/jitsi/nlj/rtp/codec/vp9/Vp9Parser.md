---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt
lang: kt
loc: 156
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StateChangeLogger.kt]]"
---
## Purpose

VP9 stream-level parser. It tracks which spatial/temporal layers each SSRC actually sends, rebuilds the encoding's layer graph when a keyframe carries a scalability structure, synthesizes temporal layers for flexible-mode streams, and sets the K-SVC soft-dependency flag from observed inter-layer dependency. It never rewrites packets.

## In the system

Built by `VideoParser.checkParserType` on the first VP9 packet of a source; `parse` runs per packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:90-92, 185, 209-212, 127-129). It extends [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]], consumes [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]], and edits layer graphs of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]] held by `MediaSourceDesc`. `layeringChanged` flags propagate to `VideoParser`'s stats (VideoParser.kt:146-149). Downstream, the jvb `BitrateController` reacts to layering changes; that flow is not re-derived here.

## Behavior notes

1. `ssrcsInfo` maps each SSRC to a map of sid -> highest tid seen; `parse` updates it before anything else (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt:45-61).
2. When a packet carries a scalability structure and the parsed `N_S+1` differs from the previous count, `packetInfo.layeringChanged` is set; upstream TODO: a structure from an older-than-latest packet is applied anyway (Vp9Parser.kt:63-72).
3. On a structure, `Vp9Packet.getScalabilityStructure(eid)` rebuilds the layers. In flexible mode the announced structure lacks temporal information, so layers for every observed (sid, maxTid) are appended via `addTemporalLayers`; non-flexible mode uses the announced layers as-is (Vp9Parser.kt:73-92).
4. New layers are committed with `source.setEncodingLayers(layers, ssrc)`, and every other encoding of the source whose primary SSRC has never been seen gets its layers cleared to empty — inferred-from-signaling layering is replaced by observed layering (Vp9Parser.kt:94-100; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:160-164).
5. K-SVC detection: for a packet with sid > 0 that is inter-picture predicted, all of the packet's layer descs get `useSoftDependencies = usesInterLayerDependency` (Vp9Parser.kt:103-114). The comment notes lower-layer keyframe bitrate is then ignored in layer pricing, judged acceptable (Vp9Parser.kt:105-108).
6. Flexible-mode fallback: when a flexible-mode packet's SSRC has no layer descs at all, temporal layers up to the packet's tid are synthesized by copying the previous temporal layer, and the change is flagged (Vp9Parser.kt:116-127).
7. `addTemporalLayers(layers, sid, maxTid)` adds each missing tid in 1..=maxTid as `prevLayer.copy(tid = tid, inherit = false)` — new layers start with fresh statistics (Vp9Parser.kt:140-155).
8. Two `StateChangeLogger` probes warn on missing picture id and missing extended picture id, attaching 80 bytes of hex (Vp9Parser.kt:41-42, 129-134).

## Rust design

`struct Vp9Parser { ssrcs_info: HashMap<u32, HashMap<i32, i32>>, num_spatial_layers: i32, ... }` implementing the `VideoCodecParser` trait, owned by the receive-pipeline task with `&mut` access to the shared source (R-mx-006). Layer rebuilds go through the `MediaSourceDesc`/`RtpEncodingDesc` port so statistics inheritance and nominal-height rules stay in one place (fact 4's clearing behavior included). `layeringChanged` becomes a bit on the packet-info struct passed by `&mut`. Port facts 5-7 exactly: the soft-dependency flip and the inherit=false copy are allocation-visible behavior.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — layer arrays are rebuilt per structure-carrying keyframe (facts 3-4) and per new temporal layer in flexible mode (fact 6); copies — none per packet; locks — none (`MediaSourceDesc.setEncodingLayers` is `@Synchronized` upstream; the port's single-task ownership removes it); syscalls — none; at 10x — keyframes are per-stream and rare; nothing breaks first.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Skip the layer-array rebuild when the parsed structure is byte-identical to the current one | Removes array churn per repeated keyframe on stable streams | low | Stable streams re-send the same SS in every keyframe; identical rebuilds are wasted work (docs/10#5 item 1) |

## Tests and fixtures

Port `Vp9PacketTest.kt` (scalability-structure semantics this parser consumes) and `VideoBitrateCalculatorTest.kt` (VP9 flexible-mode and K-SVC layer pricing). Fixtures: the 19 active hex VP9 payloads from `Vp9PacketTest.kt:90-780` (the :773 sample is commented out) under `rtp/` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]] record). Risk medium; the fixture set is the review gate.

## Open questions

1. Whether any stock client relies on the layering-changed signal timing (flag set on the structure packet, not on the next packet). blocked: needs a VP9 K-SVC wire capture replayed through the ported BitrateController — no capture exists under analysis/fixtures/; resolve during the BitrateController port.
