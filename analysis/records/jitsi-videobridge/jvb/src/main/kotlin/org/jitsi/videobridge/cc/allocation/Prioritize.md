---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt
lang: kt
loc: 99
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
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/VideoType.kt]]"
---

## Purpose

Two pure functions. `prioritize` orders all conference media sources: selected sources first (in selection order), then enabled unselected sources, then sources with disabled video. `getEffectiveConstraints` maps sources to the constraints the allocator may use, zeroed for disabled sources and everything past the effective LastN.

## In the system

`BandwidthAllocator.update` calls both on every allocation run (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt:180-186). The speech-activity order arrives through the endpoint supplier (`Endpoint.getOrderedEndpoints`, Endpoint.kt:292). Effective constraints flow outward again as the `effectiveVideoConstraintsChanged` event (BandwidthAllocator.kt:221-225), which `Endpoint` turns into receiver registration and SSRC-rewrite cache updates (Endpoint.kt:659-700).

## Behavior notes

1. `prioritize` does one pass over the sources into three buckets, then sorts the selected bucket by index in the selection list and concatenates (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt:33-57).
2. Selection order for the sort is the allocator's merged list: on-stage sources first, then selected sources not already present (Prioritize.kt:50-53; BandwidthAllocator.kt:228-239).
3. Sources with a disabled `VideoType` (no video) always sort last, even when selected (Prioritize.kt:54-55).
4. Effective LastN counts the receiver endpoint too: `sources.size + 1` (Prioritize.kt:66-69).
5. The effective-constraints pass hands out `VideoConstraints.NOTHING` once `effectiveLastN` non-zero-constraint sources have been seen; disabled-video sources get NOTHING unconditionally (Prioritize.kt:71-84). So sources past LastN never consume bandwidth (BandwidthAllocator.kt:338-345).
6. `effectiveLastN` is the minimum of the receiver's lastN, the bridge-wide `jvb-last-n`, the conference-size limit, and `maxVideoSsrcs`-derived limits; -1 (unlimited) maps to `Int.MAX_VALUE` (Prioritize.kt:90-99; JvbLastN.kt:39-43).

## Rust design

Free functions in `bridge::cc::allocation`: `fn prioritize(sources: &mut Vec<SourceRef>, selected: &[SourceName])` using a stable three-way partition (no allocation with an output slice reused by the allocator), and `fn effective_constraints(sources: &[SourceRef], settings: &AllocationSettings) -> Vec<VideoConstraints>` zipped with the input order. Keep the counting rule of fact 5 exactly — its interaction with fact 4 decides who is in LastN. `calculateLastN` port: map -1 to i32::MAX, take the min, map MAX back to -1 (JvbLastN.kt:39-43).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): runs per allocation update, never per packet. Upstream allocates three lists plus the result map per run (Prioritize.kt:33-35, 76).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index-based partition into a caller-provided buffer; rank selected sources by position map instead of `indexOf` in the comparator | Removes O(n*m) selection lookups and per-run Vec churn | low | Checklist item 1: `selectedSourceNames.contains` in the partition plus `indexOf` in the sort is quadratic in the selected set (Prioritize.kt:41, 52) |

## Tests and fixtures

Port the `prioritize` ordering cases in `BitrateControllerTest` (lines 132-142) and all of `EffectiveConstraintsTest`, which pins LastN 0/1 behavior, default constraints, and disabled-video interaction. No fixture needed.

## Open questions

none
