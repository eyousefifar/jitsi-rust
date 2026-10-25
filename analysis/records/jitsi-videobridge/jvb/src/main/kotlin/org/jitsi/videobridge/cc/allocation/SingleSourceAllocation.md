---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt
lang: kt
loc: 471
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004]
touchpoints: []
rust_crates: [tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Layers.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
---
## Purpose

`SingleSourceAllocation` is the per-source working state of one allocation run. At construction it selects which layers of the source are considered and which are "preferred" and "oversend". Its `improve` method consumes bandwidth to raise the target layer, eager up to preferred, single-step above it, with an oversend exception. It also produces the suspension diagnostics.

## In the system

`BandwidthAllocator.createAllocations` builds one per source per update with the effective constraints (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt:332-351); the distribution loop calls `improve` in priority order (BandwidthAllocator.kt:269-292); `result` becomes the `SingleAllocation` in the final `BandwidthAllocation` (BandwidthAllocator.kt:313-321). Layer bitrates come from `RtpLayerDesc` measurements fed by `BitrateCalculator` (SingleSourceAllocation.kt:372-379). This is the file where the docs/02-media-plane.md#5 policy turns into layer choices.

## Behavior notes

1. Construction captures `Layers` once (fact 2 in the Layers record) and starts at `targetIdx = -1` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt:55-63).
2. `improve(remainingBps, allowOversending)` returns the bandwidth consumed, where `maxBps = remainingBps + currentTargetBitrate` (SingleSourceAllocation.kt:108-112, 156-157).
3. Empty layer list consumes nothing (SingleSourceAllocation.kt:113-115).
4. On-stage bootstrap: with no target yet and a preferred index, the loop raises the target as far as the preferred layer if each step's bitrate fits `maxBps` (SingleSourceAllocation.kt:116-124).
5. Otherwise a single step: advance only when the next layer's bitrate fits `maxBps` (SingleSourceAllocation.kt:125-129). So tile-view sources improve one layer per pass of the fixed-point loop.
6. Skip-ahead rule: after any selection, scan from the top down to the first layer whose bitrate is <= the current target's; jump there. This handles a higher-quality layer that measures cheaper than a lower one (SingleSourceAllocation.kt:130-144).
7. Oversend: only when allowed and an oversend index exists, pick the highest layer (from oversend index down) whose bitrate fits `maxBps + maxOversendBitrate` (SingleSourceAllocation.kt:146-154; BitrateControllerConfig.kt:80-92).
8. `isSuspended` = no target layer AND non-empty layers AND the first layer's bitrate > 0. Upstream notes it can mislabel a constraint-disabled source; it feeds logging only (SingleSourceAllocation.kt:160-168).
9. Suspension analysis is computed from the last `improve` call: `lastAvailableBps` (nullable, may be negative from oversend) and `lastAllowedOversending` (SingleSourceAllocation.kt:66-74, 210-227).
10. `selectLayers` returns `noLayers` for zero `maxHeight` or a source without layers (SingleSourceAllocation.kt:357-359).
11. Screenshare is treated as bursty: layer bitrates come from the smoothed long-window tracker, enabled lazily only for bursty sources and disabled when a source stops being bursty (SingleSourceAllocation.kt:360-371; RtpLayerDesc.kt:70, 90, 106).
12. Bitrate choice per layer: VLA target when `use-vla-target-bitrate` is on and signaled; else smoothed for bursty; else measured (SingleSourceAllocation.kt:372-379).
13. Dispatch by video type: CAMERA, screenshare (`DESKTOP`/`DESKTOP_HIGH_FPS`), everything else no layers (SingleSourceAllocation.kt:382-393; VideoType.kt:30, 36).
14. `selectLayersForCamera`: keep layers below the preferred height, or within `maxHeight` and at least the preferred frame rate, or exactly the minimum height; drop inactive layers unless none are active (then keep them all so forwarding can start) (SingleSourceAllocation.kt:402-432). The preferred index is the last layer at or below `max(preferredHeight, minHeight)`; camera never gets an oversend layer (SingleSourceAllocation.kt:434-441).
15. Preferred height/fps rule: when the receiver's `maxHeight` is above 180 or unlimited, preferred is config `onstage-preferred-height-px`/`onstage-preferred-framerate`; at 180 or below it is unlimited, so all temporal layers of low resolutions are considered (SingleSourceAllocation.kt:458-471; BitrateControllerConfig.kt:63-77). Unknown frame rate (negative) always counts as sufficient (SingleSourceAllocation.kt:421).
16. `selectLayersForScreensharing`: keep active layers (all when none active), filter by `maxHeight`, fall back to the minimum height layers; for the VP9 same-resolution/unknown-fps structure keep only the first unless on stage (SingleSourceAllocation.kt:284-314).
17. Screenshare preferred index: full resolution at its cheapest frame rate, except high-fps screenshare and the VP9 structure, which keep the top layer; oversend index = cheapest full-resolution layer only for on-stage with `allow-oversend-onstage` (SingleSourceAllocation.kt:316-337).

## Rust design

`struct SingleSourceAllocation { endpoint_id, source: SourceRef, constraints: VideoConstraints, on_stage: bool, layers: Layers, target_idx: isize, last_available_bps: Option<i64>, last_allowed_oversending: bool }`. Construction calls `select_layers`; `improve` ports facts 2 to 7 as straight-line code with the same order of operations, because the fixed-point loop's outcome depends on it. `select_layers` splits into `select_layers_camera` and `select_layers_screenshare` free functions returning `Layers`. `result()` builds the final `SingleAllocation`. No async, no locks; instances live only inside one allocator run. Bitrate windows (`getBitrate(now)`, smoothed, VLA) stay behind `RtpLayerDesc` accessors — do not duplicate the trackers here. `suspended_summary` becomes a `Display` impl used only by the warn log.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): constructed per source per allocation update (see the BandwidthAllocator record's PerfTest baseline of ~4.4 us per speaker switch). The per-run cost is the layer snapshot build (facts 11-12) plus the improve passes.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the sorted layer snapshot per source and invalidate on layering-change flags instead of rebuilding per update | Removes the per-layer bitrate queries per update when nothing changed | medium | Checklist item 1: layering changes are rare compared with BWE/speaker-driven updates; but staleness of bitrates is observable, so the cache must key on the layer trackers' update sequence |
| Skip-ahead scan (fact 6) as a precomputed "next cheaper-or-equal above" table per Layers | Removes the O(layers) downward scan per improve call | low | Checklist item 1: the table is a pure function of the snapshot; the scan repeats every pass of the fixed-point loop |

## Tests and fixtures

Port `SingleSourceAllocationTest` (420 loc): camera layer sets with/without constraints (lines 54-180), screenshare preferred/oversend selection including high-fps and inactive-layer cases (lines 182-345), and VP9 on-stage/off-stage behavior (lines 346-410). `BitrateControllerPerfTest` keeps the performance baseline. No wire fixture needed.

## Open questions

1. Fact 15's threshold of 180 px and the config defaults for `onstage-preferred-height-px`/`onstage-preferred-framerate` come from reference.conf; their default values were not verified here. resolved: shipped defaults are `onstage-preferred-height-px = 360` and `onstage-preferred-framerate = 30` (jitsi-videobridge:jvb/src/main/resources/reference.conf:55-56).
2. Whether `enableSmoothedBitrate`/`disableSmoothedBitrate` side effects on `RtpLayerDesc` (fact 11) can race when two receivers allocate the same source concurrently; the Rust port should own layer trackers per sender task, which removes the question. resolved: per-sender ownership removes it — recorded as the port design (layer trackers live on the sender task); upstream's allocation runs on the scheduled pool so a shared `RtpLayerDesc` is the race site, but no wire-visible interleaving is preserved by the port.
