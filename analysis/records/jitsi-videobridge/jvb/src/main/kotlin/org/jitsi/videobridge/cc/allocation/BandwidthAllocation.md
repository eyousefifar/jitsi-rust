---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt
lang: kt
loc: 110
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
---

## Purpose

`BandwidthAllocation` is the output value of the allocation algorithm: one `SingleAllocation` per media source, plus `oversending`, total ideal and target bps, and the list of sources suspended by bandwidth limits. `SingleAllocation` names the chosen target layer and the unconstrained ideal layer for one source.

## In the system

`BandwidthAllocator.allocate` builds it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt:313-321). `BitrateController`'s inner event handler compares consecutive allocations and pushes the new one to `PacketHandler.allocationChanged` (BitrateController.kt:305-321). `Endpoint` reads `forwardedSources` and `hasSuspendedSources` from it (Endpoint.kt:277, 640). `BandwidthProbing` reads the per-layer bitrates of the current allocation through `getStatusSnapshot` (BitrateController.kt:202-241).

## Behavior notes

1. `BandwidthAllocation` fields: set of `SingleAllocation`, `oversending`, `idealBps`, `targetBps` (-1 default sentinels), private `suspendedSources` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt:26-33).
2. `forwardedSources` is the set of source names with a selected target layer (BandwidthAllocation.kt:36-37).
3. `isTheSameAs` compares size, `oversending`, then matches every allocation by endpoint id, primary SSRC, video type, and target layer index. Ideal layers and bitrates are deliberately not compared (BandwidthAllocation.kt:42-51). This is the change-detection that gates `allocationChanged` events (BandwidthAllocator.kt:195, 210-212).
4. `SingleAllocation` may hold a null `mediaSource`; the secondary constructor takes the first source of a `MediaSourceContainer` (BandwidthAllocation.kt:89-95).
5. A source counts as forwarded when its target layer index is greater than -1 (BandwidthAllocation.kt:96-98).

## Rust design

Plain data types. `struct BandwidthAllocation { allocations: Vec<SingleAllocation>, oversending: bool, ideal_bps: i64, target_bps: i64, suspended_sources: Vec<String> }` and `struct SingleAllocation { endpoint_id: String, media_source: Option<Arc<MediaSourceDesc>>, target_layer: Option<RtpLayerDescId>, ideal_layer: Option<RtpLayerDescId> }`. Replace layer object references with cheap copy layer ids; `PacketHandler` resolves ids against the source descriptor when applying. Port `is_the_same_as` exactly (fact 3): its choice of compared fields is observable, because it decides when layer switches fire keyframe requests. Use `Vec` plus a small match rather than a `HashSet`; sizes are tens of sources at most.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocation runs per update tick or BWE change, not per packet. Upstream allocates a new set and runs nested `any` matching in `isTheSameAs` — O(n^2) over sources (BandwidthAllocation.kt:42-51).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Key allocations by source name/primary SSRC and diff in O(n) instead of nested `any` scans | Removes quadratic work per update at large lastN | low | Checklist item 5: at 10x scale (100+ sources) the O(n^2) compare runs on every BWE change and speaker switch |

## Tests and fixtures

Covered through `BitrateControllerTest`, which asserts forwarded sources, suspended sources, and oversending across allocation runs. No dedicated upstream test exists for this file. No fixture needed; it is a value type.

## Open questions

none
