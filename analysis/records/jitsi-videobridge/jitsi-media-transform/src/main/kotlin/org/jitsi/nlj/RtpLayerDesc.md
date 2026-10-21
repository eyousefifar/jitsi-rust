---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt
lang: kt
loc: 280
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt]]"
---

## Purpose

Abstract description of one forwardable RTP layer: its encoding/temporal/spatial ids, height, frame rate, and the measured bitrate trackers allocation prices it with. Also defines the packed 6+3+... bit "index" that the whole projection and allocation machinery uses to name a layer, plus the smoothed (long-window) bitrate mode for bursty screenshare sources.

## In the system

Concrete subclasses are `VpxRtpLayerDesc` (VP8/VP9) and `Av1DDRtpLayerDesc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt:66; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt:54). On the receive thread, `BitrateCalculator.update` calls `updateBitrate` per matching layer and flags `PacketInfo.layeringChanged` on a zero-to-nonzero transition (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-107); `VlaReaderNode` writes `targetBitrate` from video-layer-allocation signaling (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt:91). On the allocation side, `SingleSourceAllocation` toggles smoothed mode and reads `getBitrate`/`getSmoothedBitrate`/`targetBitrate` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:364-375), and `BitrateController` sums layer bitrates into targets (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:211-221). The packed `index` drives `AdaptiveSourceProjection.setTargetIndex` filtering (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:192), which is the projection side of R-mx-007.

## Behavior notes

1. Identity fields: `eid` (index in the source's encoding array), `tid`, `sid`, `height` (`NO_HEIGHT = -1`), `frameRate` (`NO_FRAME_RATE = -1.0`) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:31-60).
2. Each layer owns a `BitrateTracker` created at construction (RtpLayerDesc.kt:62-66). `updateBitrate(packetSize, nowMs)` updates it and returns true only on a zero→nonzero transition (RtpLayerDesc.kt:168-176).
3. A second, longer-window `smoothedBitrateTracker` is created lazily by `enableSmoothedBitrate(nowMs)` (double-checked locking under `@Volatile`) and dropped by `disableSmoothedBitrate()`; it costs memory per layer and one update per packet, so only screenshare sources carry it (RtpLayerDesc.kt:68-112; toggled from SingleSourceAllocation.kt:367-370).
4. `layerRate(nowMs, smoothed)`: the smoothed tracker is used only once it has a full window of history (`nowMs - createdMs >= smoothedWindowMs`); before that the method falls back to the normal tracker, so a young smoothed tracker cannot price a source near zero (RtpLayerDesc.kt:114-127).
5. `inheritFrom(other)` transfers the bitrate tracker, the smoothed tracker only when the other layer has one (dropping an established one would restart its window), and `targetBitrate` (RtpLayerDesc.kt:146-162).
6. Abstract contract: `layerId` and `index` (server-side ids), `copy`, cumulative `getBitrate(nowMs)` (layer plus dependencies), `getSmoothedBitrate(nowMs)`, and `hasZeroBitrate(nowMs)` (RtpLayerDesc.kt:61, 130-141, 178-197).
7. The packed index: `getIndex(eid, sid, tid) = (eid << 6) | (sid << 3) | tid` with negative ids clamped to 0; decode with `index >> 6`, `(index & 0x38) >> 3`, `index & 0x7` (RtpLayerDesc.kt:235-269).
8. Suspension sentinels: `SUSPENDED_INDEX = -1` and `SUSPENDED_ENCODING_ID = -1` mean forwarding is suspended; `indexString` renders -1 as "SUSP" and others as `E*eS*sT*t` (RtpLayerDesc.kt:215-233, 271-278).
9. The class is written from two thread domains: the receive thread updates trackers (fact 2), receiver-side allocator threads toggle smoothing (fact 3); that is why the smoothed pointer is volatile and guarded (RtpLayerDesc.kt:70-75).

## Rust design

An enum-free core plus codec payloads: `struct RtpLayerDesc { eid: i32, tid: i32, sid: i32, height: Option<u32>, frame_rate: Option<f64>, bitrate: BitrateTracker, smoothed: Option<SmoothedState>, target_bitrate: Option<Bandwidth>, kind: LayerKind }` where `LayerKind` is `Vpx { layer_id, index, dependencies }` or `Av1Dd { dt, ... }` — the codec subclasses' fields live in their own records ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]). The packed index functions port as free functions on `i32` with the same bit layout; suspend stays -1. Threading: the ownership split designed in the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]] record applies — the receive task mutates trackers; the allocator reads snapshots and sends enable/disable-smoothing commands into the endpoint task, which removes the volatile/double-checked-locking entirely while keeping fact 4's full-window fallback rule. Port `BitrateTracker` from `nlj/util` (separate file, later wave) with identical windows, because R-mx-004 allocation decisions must not drift.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) no allocation per packet on the normal path (tracker updates are arithmetic); the smoothed tracker adds one tracker update per packet per layer only for screenshare. (2) No copies. (3) The volatile + synchronized double-check runs per smoothed-mode toggle, not per packet — cheap, but removable. (4) No syscalls. (5) At 10x scale the cost is tracker memory per layer; bounded by source count. (6) Technique S3 (ownership) removes the cross-thread field.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Smoothed-tracker enable/disable as commands on the endpoint task instead of volatile double-checked locking | Removes cross-thread mutation of layer state; simpler memory model | low | docs/10#2 S3: allocation already communicates with endpoints through ordered channels; layer state joins that stream |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt`: it covers enable/disable smoothing, the full-window fallback of fact 4, and `inheritFrom` preserving an established smoothed tracker (RtpLayerDescTest.kt:106-144). Add Rust unit tests for the index pack/unpack round-trip (fact 7) and the SUSP sentinels. Pure logic; no fixtures.

## Open questions

- The exact window sizes (`BitrateCalculator.smoothedWindowSize` and the base tracker window) live in a later-wave file; the port must copy them verbatim or allocation prices drift (R-mx-004). Resolve when that record lands.
