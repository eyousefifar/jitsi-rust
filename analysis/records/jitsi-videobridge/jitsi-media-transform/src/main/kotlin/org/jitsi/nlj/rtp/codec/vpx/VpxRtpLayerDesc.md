---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt
lang: kt
loc: 197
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
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
---

## Purpose

`RtpLayerDesc` for VP8/VP9 scalability: a layer with explicit dependency edges. Hard `dependencyLayers` are always priced in; `softDependencyLayers` model K-SVC spatial dependencies and can be switched off per stream. Its bitrate is the de-duplicated sum over itself and all reachable dependencies.

## In the system

`Vp9Packet.getScalabilityStructure` builds the full layer graph of an encoding from a VP9 scalability structure: same-spatial lower temporal layers become hard deps, lower spatial layers become soft deps (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt:320-350). `Vp9Parser` flips `useSoftDependencies` when it detects inter-layer dependency in the stream (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Parser.kt:103-114). `BitrateCalculator.updateBitrate` feeds the per-layer trackers on every received video packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:95-103); the jvb allocation (`BitrateController`, `SingleSourceAllocation`) prices candidates through `getBitrate`/`hasZeroBitrate` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]] record).

## Behavior notes

1. Constructor takes eid, tid, sid, height, frameRate plus `dependencyLayers` and `softDependencyLayers`; it requires `tid < 8` and `sid < 8` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vpx/VpxRtpLayerDesc.kt:28-70).
2. `layerId` is `getIndex(0, sid, tid)` (id within the encoding); `index` is `getIndex(eid, sid, tid)` (VpxRtpLayerDesc.kt:100-105; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:241-248).
3. `copy(height, tid, inherit)` keeps eid, sid, dependencies, and frame rate; with `inherit` it also takes the other layer's bitrate trackers (VpxRtpLayerDesc.kt:76-88).
4. `useSoftDependencies` defaults to true and is mutable; `inheritFrom` also copies it from another `VpxRtpLayerDesc` (VpxRtpLayerDesc.kt:93, 110-115).
5. `getBitrate`/`getSmoothedBitrate` sum the values of `calcBitrate`'s map: the layer's own rate plus every distinct dependency's rate (VpxRtpLayerDesc.kt:131-133).
6. `calcBitrate` recurses over hard deps, and over soft deps only when `useSoftDependencies`, keyed by `index` in a map so shared dependencies are counted once (VpxRtpLayerDesc.kt:144-161).
7. `hasZeroBitrate` is true only when this layer and all (enabled) dependencies have zero accumulated size; it deliberately re-visits layers because a visited-set costs more than the double-visits (VpxRtpLayerDesc.kt:166-186).
8. `debugState` adds tid and sid to the base stats block (VpxRtpLayerDesc.kt:191-194).

## Rust design

`struct VpxRtpLayerDesc { base: LayerDescCore, dependency_layers: Vec<LayerRef>, soft_dependency_layers: Vec<LayerRef>, use_soft_dependencies: bool }` where `LayerRef` is an index into the encoding's layer slab instead of a Kotlin object pointer. Layers of one encoding live in one `Vec` (built by the scalability-structure port), so dependency edges are `usize` indexes and the whole graph is one allocation. `calc_bitrate` keeps the keyed-by-index map semantics (fact 6) but takes a `&mut Vec<(usize, Bandwidth)>` scratch buffer from the caller, or returns a small bitset of visited indexes. The tid<8/sid<8 `require` becomes a debug assert plus a truncating `get_index`, matching `RtpLayerDesc.getIndex`'s clamping. Shared ownership with the allocation side goes through `Arc<RwLock<...>>` only if profiling demands it; upstream's cross-thread access is stats writes on the receive path and reads on the allocation tasks, which the endpoint-task design already separates.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — one `HashMap` per `getBitrate`/`getSmoothedBitrate` call plus one boxed array per layer in the constructor (VpxRtpLayerDesc.kt:147, 60-65); copies — none per packet; locks — none in-file, but the base `debugState` calls `getBitrate` and `getSmoothedBitrate` per stats dump (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:199-207); syscalls — none; at 10x — allocation runs per candidate layer per decision round, so per-decision map churn is the first cost.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the per-call `HashMap` in `calcBitrate` with a caller-supplied scratch map or visited bitset | Removes one hash-map allocation per layer priced per allocation round | low | Layer graphs are tiny (<= 8x8); a slab index plus bitset is O(1) space and cache-friendly (docs/10#5 item 1) |

## Tests and fixtures

Port `RtpLayerDescTest.kt` (covers `VpxRtpLayerDesc` bitrate accumulation and dependencies) and the VP9 cases of `VideoBitrateCalculatorTest.kt`. Pure logic; no wire fixture required for acceptance (`fixtures_needed` is empty for this record; VP9 fixtures arrive with the packet/parser records).

## Open questions

none
