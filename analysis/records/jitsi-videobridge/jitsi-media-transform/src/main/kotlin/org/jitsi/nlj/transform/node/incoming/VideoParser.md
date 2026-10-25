---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt
lang: kt
kind: source
loc: 284
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port:
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt"
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt"
fixtures_needed: ["rtp/vp8-simulcast/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]]"
---
## Purpose

The codec dispatch hub of the video receive path. For each video packet it picks a codec-specific parser and packet type — VP8, VP9, or AV1-by-dependency-descriptor — re-types the packet, runs the codec parser, and maintains one parser instance per source SSRC. Packets it cannot dispatch pass through unparsed. This is where R-mx-002's parse-only rule meets R-mx-007's VP8/VP9/AV1 layer knowledge.

## In the system

`RtpReceiverImpl` constructs it and places it after the padding discarder and before `VideoQualityLayerLookup` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:148, 252-254). It reads payload types and the AV1 dependency-descriptor extension id from the stream information store (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:60-68; store at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:50-80). Sources arrive as `SetMediaSourcesEvent` from `Transceiver.setMediaSources`, which merges signaled sources with packet-learned state and prefers the learned values (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:241-246; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt:40-52). Codec parsers are the subclasses of `VideoCodecParser` — see the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]] record and the per-codec records for their internals. Its stats snapshot feeds `RtpReceiverStats` (RtpReceiverImpl.kt:312-315).

## Behavior notes

1. Registration: the AV1 dependency-descriptor extension id is captured from the store at startup (VideoParser.kt:64-68).
2. Payload-type gate: the packet's PT must exist in the store's payload types. Unknown PT logs an error, increments `numPacketsDroppedUnknownPt`, and drops the packet (VideoParser.kt:73-77).
3. VP8 dispatch: a `Vp8PayloadType` selects `Vp8Packet` plus a per-source `Vp8Parser` (VideoParser.kt:81-87; payload type classes at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt:128-140).
4. VP9 dispatch: a `Vp9PayloadType` selects `Vp9Packet` plus `Vp9Parser`, same shape (VideoParser.kt:89-95).
5. AV1 dispatch: when the DD extension id is negotiated and the packet carries that extension, the packet becomes an `Av1DDPacket` via `Av1DDParser.createFrom` (VideoParser.kt:97-108).
6. `parseNormalPayload` upgrade path: a VP8/VP9 packet that fails `meetsRoutingNeeds` but carries the AV1 DD extension is parsed as AV1 instead. VP8 "routing needs" are picture id plus temporal layer index; VP9's is picture id (VideoParser.kt:159-188; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt:72; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt:72-76).
7. Re-typing shares the buffer: `toOtherType` builds a new wrapper object over the same bytes, then `packetInfo.packet` is swapped and payload verification reset (VideoParser.kt:164, 182-183; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:27-29).
8. Parser reuse: `videoCodecParsers` maps SSRC to parser. `checkParserType` returns the existing parser when its type matches; on mismatch or first use it looks up the source, resets it, marks `layeringChanged`, constructs the new parser, and registers it under every encoding primary SSRC of the source (VideoParser.kt:190-215). A packet with no known source yields no parser, and the comment says `VideoQualityLayerLookup` will drop it later (VideoParser.kt:200-202).
9. After dispatch, `videoCodecParser?.parse(packetInfo)` runs the codec-level parsing even when packet re-typing produced null (AV1 createFrom can return null) (VideoParser.kt:127-129, 102-107).
10. Any exception during dispatch or parse logs the first 80 packet bytes as hex and drops the packet (VideoParser.kt:130-137).
11. Fall-through branch: for payload types with no codec branch (H264 today; the Java H264 packet parser in the tree is dead code — see the [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]] record), any existing parser for that SSRC is removed, its source is reset to the signaled layers, `layeringChanged` is set, and the packet passes through unparsed (VideoParser.kt:110-126).
12. Keyframes are counted only for `isKeyframe && isStartOfFrame`, so multi-packet keyframes count once (VideoParser.kt:139-145).
13. `handleEvent(SetMediaSourcesEvent)`: `sources` takes the merged descriptions, `signaledSources` the signaled ones; parsers keep their identity but get the fresh `source` reference; parsers for SSRCs no longer present are removed (VideoParser.kt:217-233).
14. `resetSource` restores a source's layer structure from its signaled counterpart via `setEncodingLayers`; a source with no signaled counterpart logs a warning and is left as-is (VideoParser.kt:235-245).
15. Counters `numKeyframes`, `numLayeringChanges`, `numPacketsDroppedUnknownPt` surface in node stats, JSON, and a snapshot (VideoParser.kt:146-149, 249-283).

## Rust design

Port as a sync stage `VideoParser` owned by the endpoint task (R-mx-006).

- Packet representation: an enum `VideoPacket { Generic, Vp8(Vp8View), Vp9(Vp9View), Av1DD(Av1DDView) }` over one borrowed pool buffer. Re-typing becomes a view change, which removes the per-packet wrapper allocation of fact 7 (docs/07#3.3 hand-ports the codec contexts).
- Dispatch: a `[Option<CodecKind>; 128]` table indexed by payload-type byte, rebuilt on payload-type events, replaces the per-packet map lookup of fact 2. The AV1 check follows fact 5: `av1_dd_ext_id` plus a header-extension probe.
- Parser state: `HashMap<u64 /*primary ssrc*/, CodecParser>` where `CodecParser` is an enum with `Vp8`, `Vp9`, `Av1DD` variants wrapping the ported parser structs. Type mismatch resets the source exactly as fact 8.
- Sources: `Arc<MediaSourceDesc>` list replaced wholesale on `SetMediaSourcesEvent`; parser `source` pointers become `Arc` swaps per fact 13. The `resetSource` of fact 14 must port verbatim; wrong layer resets break later layer selection.
- Error handling: fact 10's catch-all becomes `Result` propagation into a drop-with-log; the hex dump is built lazily only in the error branch, as upstream does.
- The fall-through of fact 11 is required wire behavior: H264 endpoints must still have working streams with no codec-level knowledge in the bridge.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Per packet: one wrapper object from `toOtherType` (fact 7) and occasional parser construction on type change; the wrapper goes to zero with enum views. 2. Zero buffer copies — everything shares the pool buffer. 3. Zero locks; the store map read is per packet but read-only. 4. Zero syscalls. 5. At 10x scale the parser map is bounded by signaled SSRCs; the linear `findRtpSource` runs only on parser (re)creation, not per packet (VideoParser.kt:195, 200). 6. S1/S4 apply through view typing.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Enum views instead of `toOtherType` wrapper objects | Removes one heap allocation per video packet | low | S4/S1: parse once into a borrowed view; wrapper objects per packet are pure churn at 100+ endpoints (docs/10#2) |
| Payload-type dispatch as a flat byte-indexed array | Replaces a per-packet hash lookup with an array probe | low | PT space is a dense u7; the map defends against nothing once events rebuild the table (docs/10#2 S3 spirit) |

## Tests and fixtures

No upstream test targets `VideoParser` directly (none found in `jitsi-media-transform/src/test` — verified by grep of the test tree). The dispatch logic gets coverage through the codec packet tests listed in `tests_to_port` (`Vp9PacketTest`, `Av1DDPacketTest`) plus a Rust dispatch unit test over the fixture directory `rtp/vp8-simulcast/` asserting facts 2-6, 8, 11-12: one VP8 stream with picture ids, one VP8 stream without (AV1-DD upgrade), one unknown PT, one H264 fall-through. This written plan is the gate for `decision: port` per docs/11 section 3.1 rule 2.

## Open questions

- Fact 9 lets the codec parser run on a packet whose re-typing failed (null `Av1DDPacket`). Whether `Av1DDParser.parse` tolerates that input is defined in its record; confirm during the port and keep behavior identical.
- The dead Java H264 code path suggests upstream once parsed H264 at packet level. Whether any current client needs H264 layer knowledge (e.g. for keyframe detection on H264) is unverified; resolve by testing an H264-only sender against the ported bridge. — blocker: needs the referenced upstream source (not under reference/)
