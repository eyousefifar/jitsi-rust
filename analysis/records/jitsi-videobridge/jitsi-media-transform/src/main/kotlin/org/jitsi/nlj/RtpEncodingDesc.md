---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt
lang: kt
loc: 203
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
---

## Purpose

Describes one RTP encoding: a primary SSRC, its secondary SSRCs (RTX, FEC), and the ordered set of `RtpLayerDesc` layers that make up the encoding. Its central rule is how a new layer array replaces the old one: statistics are inherited by layer id, and a remembered "nominal height" fills in heights when the new signaling omits them.

## In the system

Encodings live inside [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]], which indexes their layers and calls the `layers` setter through `setEncodingLayers` (MediaSourceDesc.kt:159-164). The parsers on the receive path drive that setter when the signaled scalability structure changes: `VideoParser` for DD-signaled encodings (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:243), `Vp9Parser` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt:94-124), and `Av1DDParser` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:126-130). `MediaSourceDesc.findRtpLayerDescs` consumes `encodingId` values built here (MediaSourceDesc.kt:140-146). Secondary SSRCs are registered from signaling via `addSecondarySsrc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:56-58); the RTX pair drives `RtxHandler` (separate record).

## Behavior notes

1. Constructor takes primary SSRC, initial layer array, and an optional eid; the eid defaults to the first layer's eid and construction fails if layers are empty and no eid is given (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:30-48).
2. `secondarySsrcs` maps SSRC to `SsrcAssociationType` (RTX, FEC). `getSecondarySsrc(type)` linear-scans and returns -1 when absent; `hasSsrc` covers primary plus secondaries (RtpEncodingDesc.kt:50-67, 129-137, 162-166).
3. `validateLayerEids`: every layer's eid must equal the encoding's eid, checked at construction and on every layer-array replacement (RtpEncodingDesc.kt:69-76, 80-82).
4. The `layers` setter: computes `useNominalHeight` = a remembered nominal height exists AND all new layers are spatial 0 AND all new heights are `NO_HEIGHT`; in that case it stamps the nominal height onto every new layer. Otherwise it recomputes and remembers the new nominal height when the set has one (RtpEncodingDesc.kt:83-113).
5. Statistics inheritance on layer replacement: new layers inherit (`inheritFrom`) the `BitrateTracker` state of old layers with the same `layerId`, so re-signaling does not reset measured rates (RtpEncodingDesc.kt:89-104; upstream notes it could be done in O(1) space because arrays are id-sorted, RtpEncodingDesc.kt:92-96).
6. `encodingId(layer) = primarySSRC or (layerId shl 32)`: a 64-bit key combining encoding identity and layer identity, used as the packet-to-layer lookup key (RtpEncodingDesc.kt:115-121, 181-183).
7. `getEncodingIds()` on a `VideoRtpPacket` maps the packet's codec-specific `layerIds` to these encoding ids (RtpEncodingDesc.kt:186).
8. `copy()` clones all layers and re-registers the secondary SSRCs (RtpEncodingDesc.kt:143-148).
9. Nominal-height rule (`getNominalHeight`): a non-empty set has a nominal height iff all layers are sid 0 (or all sid -1) and all heights are equal; the shared height is the nominal one (RtpEncodingDesc.kt:188-203).

## Rust design

`struct RtpEncodingDesc { primary_ssrc: u32, secondary_ssrcs: SmallVec<(u32, SsrcAssociationType)>, layers: Vec<RtpLayerDesc>, eid: i32, nominal_height: Option<u32> }`. `NO_HEIGHT` becomes `Option<u32>`; `-1` sentinels disappear (RtpLayerDesc constants port to the layer record). Layer replacement is a method `set_layers(&mut self, new: Vec<RtpLayerDesc>)` that ports facts 4 and 5 exactly: nominal-height fill, tracker inheritance keyed by `layer_id`, nominal-height recompute. Keep the id validation as a debug assert plus a typed error — upstream's `require` (fact 3) maps to returning the error, never a panic in the bridge. `encoding_id` is a free function returning u64 with the same formula. The eid fits i32; keep `SUSPENDED_ENCODING_ID = -1` semantics from the layer record. Statistics inheritance requires `RtpLayerDesc` to be cloneable with its tracker; that is the layer record's design.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) `ssrcs` allocates a fresh `HashSet` per call and `copy()` allocates per layer — both are signaling-frequency, not packet-frequency. The `oldLayerMap` in the setter allocates per layer replacement (RtpEncodingDesc.kt:97); upstream itself notes the O(1)-space single pass is possible (RtpEncodingDesc.kt:92-96). (2) No packet copies. (3) No locks; the receive thread is the only writer, matching MediaSourceDesc's ownership split. (4) No syscalls. (5) At 10x scale nothing here dominates; layer counts per encoding are small. (6) No S-technique applies beyond allocation discipline.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass id-matched statistics inheritance (both old and new arrays sorted by layer id) instead of building `oldLayerMap` | Removes one HashMap allocation per re-signaling event | low | docs/10#5 item 1: the upstream comment states the invariant (id-sorted arrays) that makes the map redundant |

## Tests and fixtures

No dedicated upstream test file. `decision: port` with reason: this class's rules (eid validation, nominal-height fill, tracker inheritance) are asserted indirectly by `MediaSourceDescTest` and `VideoBitrateCalculatorTest`; the Rust port should still add direct unit tests for facts 4, 5, and 9 as part of the module's test suite. No fixtures.

## Open questions

- Whether `sid == -1` layers (fact 9's second branch) still occur with current VP8 signaling. Resolve when porting [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]].
