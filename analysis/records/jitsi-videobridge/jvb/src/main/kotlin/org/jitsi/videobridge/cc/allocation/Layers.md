---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt
lang: kt
loc: 77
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
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
---

## Purpose

`LayerSnapshot` freezes one `RtpLayerDesc` with the bitrate the allocator will use for it, plus the raw measured bitrate and the sender-signaled VLA target bitrate. `Layers` is the immutable ordered list of snapshots an allocation considers, with the indices of the "preferred" and "oversend" layers.

## In the system

`SingleSourceAllocation.selectLayers` builds a `Layers` per source per update (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:57, 337, 441). The improve loop and suspension analysis read `preferredIndex`, `oversendIndex`, and the bitrates (SingleSourceAllocation.kt:108-158, 167-193). `idealLayer` feeds `SingleAllocation.idealLayer` (SingleSourceAllocation.kt:261-267).

## Behavior notes

1. `LayerSnapshot.bitrate` selection: VLA target when `use-vla-target-bitrate` is on and signaled; else smoothed measured bitrate for bursty (screenshare) sources; else the measured bitrate (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt:25-40; SingleSourceAllocation.kt:374-378).
2. `summary()` prints the allocation bitrate, and mentions measured/VLA only when they differ from it (Layers.kt:43-54).
3. `Layers` order is ascending by preference, not necessarily by bitrate (Layers.kt:57-59).
4. `preferredIndex` marks the layer up to which the allocator improves eagerly; `oversendIndex` -1 disables oversending (Layers.kt:62-68).
5. `idealLayer` is the last entry, `noLayers` is the empty shared instance with both indices -1 (Layers.kt:70-76).

## Rust design

`struct LayerSnapshot { layer: LayerRef, bitrate: u64, measured_bitrate: u64, vla_target_bitrate: Option<u64> }` where `LayerRef` is a copy id into the source's layer table plus cached height/frame_rate/index. `struct Layers { layers: Vec<LayerSnapshot>, preferred_index: isize, oversend_index: isize }` with `ideal()` and `NO_LAYERS` constant. Pure data; no traits, no async. Build it from `MediaSourceDesc` view accessors without cloning descriptors.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): created per source per allocation update (control path), never per packet. One `Vec` per source per update; bitrates are cached so `getBitrate(now)` runs once per layer per update (SingleSourceAllocation.kt:364-380).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse the per-source snapshot buffer across updates inside the allocator | Removes one Vec alloc per source per update | low | Checklist item 1: bounded shape, update rate scales with conference churn |

## Tests and fixtures

Covered by `SingleSourceAllocationTest`, which pins the layer sets and preferred/oversend indices for camera, screenshare, high-fps, VP9, and inactive-layer cases (lines 54-410). No fixture needed.

## Open questions

none
