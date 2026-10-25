---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt
lang: kt
loc: 488
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: high
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
---
## Purpose

Decides, per incoming VP9 frame, whether to forward it given the allocator's target quality index. It tracks the currently-forwarded encoding and spatial layer, switches encodings on keyframes and spatial layers in-encoding, applies K-SVC dependency rules (`isUpperLevelReference`, `usesInterLayerDependency`), and filters temporal layers — while raising `needsKeyframe` whenever it cannot reach the target (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt:34-39). It is the VP9 sibling of the VP8 `VP8QualityFilter` record; the shared target-index encoding (`RtpLayerDesc` eid/sid/tid packing) is not re-derived here.

## In the system

One instance lives inside `Vp9AdaptiveSourceProjectionContext`, which calls `acceptFrame` once per new frame with the incoming encoding, the target index, and the receive time, and consumes the returned `AcceptResult` (accept, isResumption, mark) (Vp9AdaptiveSourceProjectionContext.kt:108-121; Vp9QualityFilter.kt:100-120). The context also queries `needsKeyframe` per packet (Vp9AdaptiveSourceProjectionContext.kt:550-556). Upstream marks the class thread-safe and `@Synchronized`, but the code comments note only one thread reaches `acceptFrame` in practice (Vp9QualityFilter.kt:36-38, 88-91, 100).

## Behavior notes

1. State: `mostRecentKeyframeGroupArrivalTime` (nullable), `needsKeyframe`, `internalTargetEncoding` (starts suspended), `internalTargetSpatialId`, `currentIndex` (starts `SUSPENDED_INDEX`), and a `layers: BooleanArray(8)` of which spatial layers are currently being forwarded (Vp9QualityFilter.kt:50-84). Constants: `MIN_KEY_FRAME_WAIT = 300 ms`, `MAX_VP9_LAYERS = 8` (Vp9QualityFilter.kt:481, 486).
2. `acceptFrame` runs `doAcceptFrame`, then computes `mark`: for inter-picture-predicted frames, the frame's spatial layer equals the sid of `currentIndex`; for intra frames, the sid of the external target (with an upstream comment admitting the wrong-if-not-encoding case) (Vp9QualityFilter.kt:109-116). `isResumption` means `currentIndex` moved off suspended this call, and an assertion claims every such path accepts (Vp9QualityFilter.kt:117-119).
3. Target change: when the external target encoding differs from the internal one, it is copied, and a keyframe is requested unless the target is suspended or already current (Vp9QualityFilter.kt:131-140).
4. Suspended target: `currentIndex` is set suspended and the frame is dropped immediately (Vp9QualityFilter.kt:141-146).
5. Keyframes: `acceptKeyframe` decides; on accept, the `layers` array resets so only layer 0 is forwarded (Vp9QualityFilter.kt:149-160).
6. Non-keyframes with an active encoding: if the filter is out of the switching phase and an upscale/downscale looks possible, `needsKeyframe` is raised — the upstream comment describes "rogue" base-layer keyframes leaking (Vp9QualityFilter.kt:162-172). Non-keyframes of an encoding other than the current one are always dropped (Vp9QualityFilter.kt:173-176).
7. Spatial target adjustment: when the frame's scalability structure lists fewer spatial layers than the target sid, the effective target is lowered to `numSpatialLayers - 1` until the BitrateController reruns (Vp9QualityFilter.kt:196-200).
8. K-SVC dependency gate, `canForwardLayer`: forward only if the layer's pictures are already being forwarded or the frame is intra-picture, and only if the layer below is forwarded or the frame does not use inter-layer dependency (Vp9QualityFilter.kt:202-203).
9. Switching: `wantToSwitch` when the frame's layer is between the current layer and the target (either direction), or the current layer no longer exists in the structure; a switch moves `currentIndex` when it can forward, otherwise requests a keyframe; `internalTargetSpatialId` is updated either way (Vp9QualityFilter.kt:205-226).
10. Forwarding want: the frame's layer equals the current layer, or is lower while marked `isUpperLevelReference`; accept is want AND can; TL0 frames (temporal <= 0) update `layers[spatialLayer] = accept` (Vp9QualityFilter.kt:228-245).
11. Temporal filter after spatial acceptance: pending downscale (current above target) accepts only TL0 (`temporal < 1`); pending upscale accepts everything; otherwise accept tid <= target tid, raising `currentIndex`'s tid when the frame's tid exceeds it (Vp9QualityFilter.kt:255-272). A code comment notes `isSwitchingUpPoint` is ignored because current encoders always set it (Vp9QualityFilter.kt:253-254).
12. Non-keyframe while suspended: dropped — a keyframe is required to resume (Vp9QualityFilter.kt:273-282).
13. `isOutOfSwitchingPhase`: null receive time means in-phase; no keyframe-group time means out; otherwise out when more than 300 ms passed since the group's first keyframe (Vp9QualityFilter.kt:292-302).
14. `isPossibleToSwitch`: false for suspended incoming encoding; true when upscaling looks possible (incoming above current and current below target) or downscaling looks possible (incoming below current and current above target) (Vp9QualityFilter.kt:308-328).
15. `acceptKeyframe` clears `needsKeyframe` on every keyframe, regardless of outcome (Vp9QualityFilter.kt:362-364). Out of phase (first keyframe of a group): accepted when `incomingEncoding <= internalTargetEncoding`, switching `currentIndex` when the encoding differs — a 720p keyframe for a 180p target is skipped because a lower one must follow (Vp9QualityFilter.kt:365-388). In phase: accepted for upscale (`current <= incoming <= target`) or downscale (`incoming <= target < current`), switching `currentIndex` on each; otherwise dropped (Vp9QualityFilter.kt:389-423).
16. Invalid (negative) incoming encoding on a keyframe logs an error and drops the frame; keyframes above TL0/SID0 only warn (Vp9QualityFilter.kt:346-356).

## Rust design

`struct Vp9QualityFilter` with the six state fields as plain values (`most_recent_keyframe_group_arrival_time: Option<Instant>`, `needs_keyframe: bool`, `internal_target_encoding: i32`, `internal_target_spatial_id: i32`, `current_index: i32`, `layers: [bool; 8]`). `fn accept_frame(&mut self, frame: &Vp9Frame, incoming_encoding: i32, external_target_index: i32, received_time: Option<Instant>) -> AcceptResult`. No async, no locks (single-owner, R-mx-006). Layer-index packing goes through the ported `RtpLayerDesc` helpers (`getEidFromIndex`/`getSidFromIndex`/`getTidFromIndex`/`getIndex`), matching the VP8 filter's port. `Instant` is `Option` to keep the null-receive-time branch of fact 13. Debug state derives `serde::Serialize`; the trace fields go through `tracing`. Port facts 2-15 as pure functions of state where possible so `Vp9QualityFilterTest` maps one-to-one.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per frame — arithmetic and a fixed 8-slot array; zero allocations; no copies, no syscalls; one monitor acquire per frame from `@Synchronized` upstream, removed by ownership. At 10x scale nothing grows; the filter is O(1) per frame. The marker decision (fact 2) rides along with acceptance, so there is no second pass.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop `@Synchronized`; endpoint task owns the filter | One lock acquire per frame removed | low | Accept path is per-endpoint ordered (R-mx-006); the upstream comments already say one thread reaches it (Vp9QualityFilter.kt:88-91) |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt` (674 loc; a worklist item keyed to this file) wholesale — it is the direct oracle for facts 2-15. `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt` covers the integration through the context. Pure logic, no wire fixture required for acceptance; `fixtures_needed` is empty.

## Open questions

1. Fact 11 ignores `isSwitchingUpPoint` per the upstream TODO. Whether any encoder sets it false in a way that would change filtering is unverified. resolved: the upstream test does vary it — `isSwitchingUpPoint = false` in the base helper (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt:459) and `tLayer > 0` in the other scenarios (:502, :550, :603, :657) — and the filter's asserted outcomes hold in both, so port the ignore-behavior as-is; the ported test covers the variation.
2. Fact 2's marker rule for intra frames uses the external target sid even when that layer is not being encoded (upstream comment admits the wrong case). Keep exactly; do not "fix" without an upstream behavioral test. resolved: decision recorded — port the rule verbatim, no fix; changing it requires an upstream behavioral test that does not exist in this tree.
