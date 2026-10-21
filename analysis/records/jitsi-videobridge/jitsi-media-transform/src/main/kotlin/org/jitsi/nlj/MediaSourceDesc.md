---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt
lang: kt
loc: 222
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
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
---

## Purpose

Describes one media source (RFC 7656 sense): a set of `RtpEncodingDesc` encodings of the same logical source, ordered by subjective quality from low to high. It maintains lookup tables from received packets to layers and from quality index to layer, and answers "what is this source's current bitrate at or below quality index N". This is the bridge-side data model that bandwidth allocation prices (docs/02-media-plane.md#4.3).

## In the system

Sources are created by signaling (`MediaSourceFactory`) and pushed through `Transceiver.setMediaSources` into [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]], which preserves old instances to keep their measured statistics. On the receive pipeline thread, `BitrateCalculator` resolves each video packet to layers via `findRtpLayerDescs` and updates their rates (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-107); `VideoParser` and the VP9/AV1 parsers rewrite layer sets via `setEncodingLayers` when the signaled scalability structure changes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:243; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt:94-124). On the receiver-side allocation thread, `SingleSourceAllocation` iterates `source.rtpLayers`, toggles smoothed bitrate, and reads per-layer bitrates (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:364-375). Because these are different threads, nearly every method is `@Synchronized` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt:81-82, 117-164, 169-197).

## Behavior notes

1. Constructor: `rtpEncodings` ordered low to high quality, `owner` (sending endpoint), `sourceName`, `videoType` defaulting to `CAMERA`, `synthetic` flag for bridge-generated sources (MediaSourceDesc.kt:37-61).
2. Two caches: `layersById` maps `encodingId(layer)` (= primarySSRC OR (layerId << 32)) to layer; `layersByIndex` maps the quality `index` to layer. Both rebuilt by `updateLayerCache`, run at init and on every `setEncodingLayers` (MediaSourceDesc.kt:63-104, 159-164; encodingId formula at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:181-183).
3. `getBitrate(nowMs, idx)` walks the layer indices at or below `idx` from highest down and returns the first non-zero layer bitrate; 0 bps if all are zero (MediaSourceDesc.kt:107-126). This implements the "fall back to the best active lower layer" rule of allocation.
4. `primarySSRC` is the first encoding's primary SSRC (MediaSourceDesc.kt:134-135). `matches(ssrc)` compares against it only, as a cheap identity test (MediaSourceDesc.kt:182-191); `hasSsrc` checks all encodings' primary and secondary SSRCs (MediaSourceDesc.kt:193-197).
5. `findRtpLayerDescs(videoRtpPacket)` maps the packet's `getEncodingIds()` through `layersById`, returning zero or more layers (MediaSourceDesc.kt:140-146; the ids are built at RtpEncodingDesc.kt:186).
6. `getEncodingLayers(ssrc)` returns a copy of one encoding's layer array; `setEncodingLayers(layers, ssrc)` installs a new array into the encoding (which inherits rate statistics by layer id, see the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]] record) and rebuilds the caches; unknown ssrc is a no-op (MediaSourceDesc.kt:151-164).
7. `copy()` deep-clones the source, keeping owner, name, videoType, synthetic, and each encoding's inherited statistics (MediaSourceDesc.kt:166-176). The array extension `copy()` at line 203 maps it over arrays.
8. Array-level helpers used by callers: `findRtpSource`/`findRtpSourceByPrimary`/`findRtpSource(packet)`, `findRtpLayerDescs(packet)`, and `findRtpEncodingId(packet)` which scans sources in order and returns the first encoding whose SSRCs contain the packet SSRC (MediaSourceDesc.kt:200-222; used by VideoQualityLayerLookup.kt:42).

## Rust design

docs/07-rust-port-architecture.md#4 assigns each endpoint's receive pipeline to one task; allocation runs in the conference actor. Upstream needs `@Synchronized` because both touch the same `MediaSourceDesc`. The port splits the model along that seam instead of sharing a locked object:

- `struct MediaSourceDesc { encodings: Vec<RtpEncodingDesc>, owner: String, source_name: String, video_type: VideoType, synthetic: bool, layers_by_index: Vec<Option<RtpLayerDesc>> }`. The quality `index` packs eid/sid/tid into 6+ bits (`getIndex`, RtpLayerDesc.kt:241-248), so a small `Vec` or `[Option<_>; 64]` per encoding beats a `TreeMap`.
- The receive thread owns the mutable model. The allocator needs only periodic snapshots: publish an `Arc<SourceSnapshot>` (layer indices, heights, current bitrates, smoothed flags) through a oneshot/ring updated on the stats tick. This keeps R-mx-004 semantics (allocator reads the same measured rates) without a lock per packet.
- `getBitrate(nowMs, idx)` stays a plain function over the snapshot layers in descending index order.
- `setEncodingLayers` becomes an owned-array swap; the per-layer statistics transfer lives in the `RtpEncodingDesc` port.
- SSRCs are `u32`; `encoding_id` becomes `u64` via `(ssrc as u64) | ((layer_id as u64) << 32)`, same formula as fact 2.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) `findRtpLayerDescs` allocates a `Collection` per video packet plus per-encoding-id map lookups; the snapshot design removes both. `getEncodingLayers` allocates a copy per call, but callers are signaling-driven, not per packet. (2) No packet copies here; this is metadata. (3) Every public method takes the monitor; the receive thread and allocator threads contend on it — the biggest cost in this file. (4) No syscalls. (5) At 10x scale the monitor becomes a cross-thread bottleneck between the receive path and per-receiver allocators; locks break first. (6) Techniques S3 (ownership instead of locks) and the S1 spirit (no per-packet heap).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-owner model plus `Arc` snapshots for allocation | Removes one lock acquire/release per packet and per allocator pass | medium: snapshot staleness must match upstream update cadence | docs/10#2 S3: ordered per-endpoint processing already serializes writes; a lock only adds contention |
| Layer lookup as fixed index table instead of HashMap + TreeMap | O(1) index into a packed 6-bit space; no hashing per video packet | low | The index space is small and dense by construction (RtpLayerDesc.kt:241-248); hash maps are pure overhead |
| `findRtpLayerDescs` returns a small `ArrayVec` (max 2-3 layers per packet) | Zero heap per video packet on the lookup path | low | docs/10#2 S1: a packet matches at most a handful of layers; heap churn per packet is waste |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt`. It exercises layer cache building, `getBitrate` fallback ordering, SSRC matching, and copying with inherited statistics. Pure logic; no wire fixtures needed.

## Open questions

- The exact staleness upstream exposes between a layer-rate update on the receive thread and an allocator read: upstream lets the monitor serialize them, so an allocator can see a mid-stream update. The snapshot port must pick an update tick; resolve by checking the allocator's stats cadence when porting [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]].
