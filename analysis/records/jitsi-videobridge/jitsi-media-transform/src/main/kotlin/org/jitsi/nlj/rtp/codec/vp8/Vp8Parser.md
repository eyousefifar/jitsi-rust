---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt
lang: kt
loc: 67
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StateChangeLogger.kt]]"
---

## Purpose

VP8 stream-level parser. It pushes keyframe-sniffed heights into the source's layer descriptions and logs packet-format variants the bridge cannot route (missing picture id, missing extended picture id, TID without TL0PICIDX). It never rewrites packets.

## In the system

Built by `VideoParser.checkParserType` on the first VP8 packet of a source and stored per primary SSRC; `parse` then runs per packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:82-84, 185, 209-212, 127-129). It extends [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]] and consumes [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]. Height updates land in the `RtpEncodingDesc.layers` setter, which inherits rate statistics by layer id (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:80-111).

## Behavior notes

1. When `vp8Packet.height > -1`, every layer of the packet's encoding is replaced by `layer.copy(height = vp8Packet.height)` and assigned through `enc.layers`; the setter inherits statistics by matching layer id (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt:43-52; RtpEncodingDesc.kt:80-111).
2. Upstream TODO: a height from a packet older than the latest seen height is applied anyway; out-of-order heights are not filtered (Vp8Parser.kt:45-47).
3. Three `StateChangeLogger` probes log on boolean state change, attaching the first 80 bytes of the packet as hex: missing picture id, missing extended picture id, TID with missing TL0PICIDX (Vp8Parser.kt:38-41, 54-65).
4. The probe conditions are: `hasPictureId`, `hasExtendedPictureId`, and `hasTL0PICIDX || !hasTemporalLayerIndex` — i.e. a TID present without TL0PICIDX is the failure (Vp8Parser.kt:54-65).

## Rust design

`struct Vp8Parser { source: SharedSource, missing_picture_id: StateLogger, missing_ext_picture_id: StateLogger, tid_without_tl0: StateLogger }` implementing the `VideoCodecParser` trait. Height update calls `encoding.set_layers(...)` so the statistics-inheritance rule of fact 1 stays in one place (the `RtpEncodingDesc` port). The hex-dump log closure runs only when the log level is enabled (`tracing` lazy fields). Keep the TODO of fact 2 as a documented limitation, not a fix; silently filtering old heights could change which height allocation sees.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet — a new layers array per keyframe only (fact 1); copies — none per non-keyframe packet; locks — none; syscalls — none; at 10x — nothing here breaks; the cost is per keyframe, not per packet.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Only rebuild the layers array when the height actually differs from the current layer heights | Removes an array copy per keyframe on streams with stable heights | low | Keyframes repeat at intervals; identical rebuilds are wasted work (docs/10#5 item 1) |

## Tests and fixtures

No dedicated upstream unit test for `Vp8Parser`; it is exercised by `VideoBitrateCalculatorTest.kt` and `VP8AdaptiveSourceProjectionTest.java` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]] record). `tests_to_port` is empty for that reason; acceptance rides on those suites plus a `rtp/` fixture VP8 keyframe carrying a parseable height.

## Open questions

none
