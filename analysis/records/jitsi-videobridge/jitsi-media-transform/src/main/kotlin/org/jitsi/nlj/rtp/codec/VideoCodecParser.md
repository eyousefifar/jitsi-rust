---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt
lang: kt
loc: 43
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
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
---

## Purpose

Abstract base for codec-specific parsing of one video source. A subclass inspects received packets and updates the source's layer descriptions with facts that need more than one packet (heights, scalability structures, decode targets). It also owns the lookup helpers that map a packet back to its encoding and layers.

## In the system

`VideoParser` is the only constructor of subclasses. It keeps one parser per primary SSRC in `videoCodecParsers`, builds it on first packet for a source, and calls `parse(packetInfo)` per packet after upgrading the packet type (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:62, 127-129, 209-212). On `SetMediaSourcesEvent` it re-points each parser's `source` to the new `MediaSourceDesc` object instead of rebuilding parser state (VideoParser.kt:219-230). The parser runs inside the receive pipeline between the discarders and the bitrate calculator (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:248-258, 253). Subclasses: [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]].

## Behavior notes

1. State is one mutable field: `var source: MediaSourceDesc`. It is swapped on re-signaling, so subclasses must not cache source-derived data across events (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt:30-32).
2. `parse(packetInfo)` is abstract; the contract is "update layer information from received packets and verify stream consistency" (VideoCodecParser.kt:24-33).
3. `findRtpEncodingDesc(packet)` delegates to `source.findRtpEncodingDesc(packet.ssrc)` and returns null for an unknown SSRC (VideoCodecParser.kt:35-40; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:149).
4. `findRtpLayerDescs(packet)` delegates to `source.findRtpLayerDescs`, which resolves the packet's layer ids against a cache maintained by `MediaSourceDesc` (VideoCodecParser.kt:42; MediaSourceDesc.kt:141-148, 160-164).

## Rust design

A `trait VideoCodecParser { fn parse(&mut self, packet: &mut PacketInfo) }` plus a shared `find_encoding_desc`/`find_layer_descs` helper on the source type. `source` stays mutable: the receive-pipeline task owns both the sources array and the parser map, so `&mut` access needs no lock (R-mx-006). Re-signaling replaces the `Arc`-shared source in place, matching fact 1. The three subclass structs implement the trait; dispatch is a plain enum or trait object per SSRC, mirroring `videoCodecParsers`. No async, no I/O. MediaSourceDesc record does not exist yet; its lookup API is cited, not re-derived.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this file is dispatch only. Zero allocations, zero copies, zero locks, zero syscalls per packet inside it. The SSRC-to-encoding lookup it exposes is a small linear scan (MediaSourceDesc.kt:149) over at most a few encodings; acceptable. Technique check: none applies; the cost lives in the subclasses.

## Tests and fixtures

No upstream test targets this base class directly. It is exercised through the subclass tests: `Vp9PacketTest.kt`, `Av1DDPacketTest.kt`, and `VideoBitrateCalculatorTest.kt` (see subclass records). `tests_to_port` is empty for that reason; the subclass records carry the acceptance tests.

## Open questions

none
