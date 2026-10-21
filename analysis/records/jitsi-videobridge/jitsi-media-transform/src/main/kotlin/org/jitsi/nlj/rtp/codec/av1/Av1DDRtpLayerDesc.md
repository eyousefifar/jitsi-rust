---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt
lang: kt
loc: 123
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
---

## Purpose

`RtpLayerDesc` for AV1 decode targets. AV1 layers are named by decode target (DT), not by (spatial, temporal) coordinates, so this class prices each decode target's own bitrate only, with no dependency recursion, and packs its index as `(eid << 6) | dt`.

## In the system

Only [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]'s `getScalabilityStructure` extension constructs it, one per active decode target, inside an `RtpEncodingDesc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt:197-209). Statistics are fed by `BitrateCalculator.updateBitrate` through the base class (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-103); the jvb allocation prices it through the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]] API (see that record for `BitrateController`/`SingleSourceAllocation`).

## Behavior notes

1. Constructor adds `dt` (decode target) to the base eid/tid/sid/height/frameRate fields (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt:25-54).
2. `layerId` is `dt`; `index` is `getIndex(eid, dt)` (Av1DDRtpLayerDesc.kt:62-63).
3. `getIndex` clamps negative eid/dt to 0 and packs `(eid shl 6) or dt` — six bits of decode target per encoding (Av1DDRtpLayerDesc.kt:100-105).
4. `getBitrate` and `getSmoothedBitrate` return this layer's own rate only; there is no dependency walk (Av1DDRtpLayerDesc.kt:65-67).
5. `hasZeroBitrate` checks only this layer's accumulated size (Av1DDRtpLayerDesc.kt:69).
6. `copy(height, tid, inherit)` keeps eid, dt, sid, frame rate and optionally inherits statistics (Av1DDRtpLayerDesc.kt:55-60).
7. `SUSPENDED_INDEX = -1` and `SUSPENDED_DT = -1` name suspended forwarding; `getDtFromIndex` masks with `0x3f`, unspecified for the suspended index; `indexString` renders `Edt` ids or `SUSP` (Av1DDRtpLayerDesc.kt:85-121).
8. `debugState` adds dt to the base stats block (Av1DDRtpLayerDesc.kt:74-76).

## Rust design

`struct Av1DdRtpLayerDesc { base: LayerDescCore, dt: i8 }` implementing the same layer trait as `VpxRtpLayerDesc` but with `get_bitrate`/`has_zero_bitrate` reading only its own tracker (facts 4-5). The packing helpers (fact 3, 7) are free functions next to `RtpLayerDesc::get_index`; keep the 6-bit DT field width so layer indexes stay identical to upstream in stats and logs. No async, no I/O; lives in the allocation-side slab built by the AV1 scalability-structure decoder.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — none per packet (bitrate is a direct tracker read); copies — none; locks — none; syscalls — none; at 10x — nothing breaks. This class is cheaper than its VPX sibling by design: no recursion. Technique check: none applies; it is a flat record.

## Tests and fixtures

Covered by `Av1DDPacketTest.kt`, which asserts per-layer `dt`, `layerId`, `index`, `height`, and `frameRate` for the decoded L3T3 structure (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:214-231). No separate fixture needed; acceptance rides on that suite.

## Open questions

none
