---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt
lang: kt
loc: 470
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilterTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java]]"
---
## Purpose

Decides, per incoming AV1 frame, whether the bridge forwards it, given the allocation target (encoding plus decode target). It tracks the currently forwarded index, drives encode and decode-target switches, and raises `needsKeyframe` when a switch cannot be done from an inter frame. AV1 analogue of `VP8QualityFilter`, extended with decode-target (DT) switching.

## In the system

One instance lives inside `Av1DDAdaptiveSourceProjectionContext`, which calls `acceptFrame` on every new frame and reads `needsKeyframe` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:56-59, 108-111, 605-611). It borrows the context's `av1FrameMaps` to verify frame-dependency chains during DT switches (Av1DDQualityFilter.kt:42-44). Index/DT/encoding arithmetic is `Av1DDRtpLayerDesc` (`getIndex`, `getDtFromIndex`, `SUSPENDED_DT`) and `RtpLayerDesc` (`getEidFromIndex`, `SUSPENDED_ENCODING_ID`, `SUSPENDED_INDEX`) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt:89-117; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:218-255). DTI semantics and `canSwitchWithoutKeyframe` come from the rtp module's template structure (rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt:464).

## Behavior notes

1. State: `currentIndex` (SUSPENDED_INDEX when nothing is forwarded), `internalTargetEncoding`, `internalTargetDt`, `needsKeyframe`, and the arrival time of the most recent keyframe group (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt:53-84).
2. `acceptFrame` wraps `doAcceptFrame`, then computes: `mark` (frame's spatial id equals the current DT's spatial id), `isResumption` (SUSPENDED to non-SUSPENDED), `dtChanged`, and `newDt` (current DT when the index changed or the frame signaled `activeDecodeTargets`, else null) (Av1DDQualityFilter.kt:100-129).
3. Both `isResumption` and "dtChanged with a live DT" carry `check(accept)` invariants: every path that leaves suspend or changes DT also accepts (Av1DDQualityFilter.kt:112-126).
4. A changed external target encoding updates `internalTargetEncoding` and requests a keyframe when the target is neither suspended nor the current encoding; a suspended target stops forwarding immediately and returns false (Av1DDQualityFilter.kt:137-155).
5. Keyframes go to `acceptKeyframe`; non-keyframes of a live encoding first run the "rogue base layer keyframe" heuristic — out of switching phase plus a possible switch raises `needsKeyframe` (upstream comment documents leaking base-layer keyframes) (Av1DDQualityFilter.kt:156-176).
6. Non-keyframes of another encoding than the current one are dropped (Av1DDQualityFilter.kt:173-176).
7. A non-keyframe without `frameInfo` is dropped with `needsKeyframe = true` (templates could not be decoded) (Av1DDQualityFilter.kt:190-193).
8. When the frame signals `activeDecodeTargets` that excludes the external target DT, the frame is dropped with a warning (Av1DDQualityFilter.kt:201-211).
9. DT switch within an encoding: allowed without a keyframe only when the frame's DTI for the target DT is SWITCH and every `fdiff` dependency frame was accepted (verified through the frame map); otherwise `needsKeyframe` unless `canSwitchWithoutKeyframe` (Av1DDQualityFilter.kt:213-235).
10. Final accept rule for non-keyframes: switching down encodings requires DTI SWITCH or REQUIRED for the current DT; otherwise any DTI except NOT_PRESENT (Av1DDQualityFilter.kt:237-242).
11. `isOutOfSwitchingPhase` is true 300 ms (`MIN_KEY_FRAME_WAIT`) after the last keyframe-group arrival, or immediately when no group was seen (Av1DDQualityFilter.kt:261-271, 463-469).
12. `acceptKeyframe` picks `indexIfSwitched`: the external target index when the encodings match; `getIndex(currentEncoding, internalTargetDt)` when the incoming encoding matches the internal target and `internalTargetDt != -1`; otherwise the highest DT present in the frame. The keyframe need is cleared regardless of the outcome (Av1DDQualityFilter.kt:339-353).
13. Out of switching phase (first keyframe of a group): accept and adopt `indexIfSwitched` only when the incoming encoding is at or below the internal target and its DTI is not NOT_PRESENT — a 720p first keyframe is skipped because a lower one must follow (Av1DDQualityFilter.kt:354-376).
14. Within the 300 ms window: accept upscale (`current <= incoming <= internalTarget`) or downscale (`incoming <= internalTarget < current`) under the same DTI condition (Av1DDQualityFilter.kt:377-412).
15. `internalTargetDt` is initialized to SUSPENDED_DT and never written again in this file, so the second branch of fact 12 is dead code as shipped (Av1DDQualityFilter.kt:77, 342-343) — verified by grep of the file; whether a sibling (e.g. VP9) shares the pattern by design stays `unverified` — blocker: needs upstream git history (shallow clone).

## Rust design

`struct Av1DdQualityFilter<'a>` (or owned map reference) with the five state fields; `accept_frame(&mut self, frame: &mut Av1DdFrame, incoming_encoding: i32, external_target_index: i32, received_time: Option<Instant>) -> AcceptResult`. The Kotlin `@Synchronized` annotations drop: the context calls it from one ordered task (R-mx-006). Encode the `check` invariants of fact 3 as `debug_assert!` plus a typed `AcceptResult` that the context treats as authoritative — never silently violate them. Time handling: `Option<Instant>` with the same 300 ms constant. Keep the exact ordering of facts 4-10; the upstream decision tree is the wire-visible behavior (which frames a receiver sees), and any reordering changes freeze/flicker behavior. The dead `internalTargetDt` branch (fact 15) is ported as a comment, not code.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — none per frame (all scalar state; `AcceptResult` is stack-sized); copies — none; locks — upstream `@Synchronized` on the filter, removed by ownership; syscalls — none; at 10x — the fdiff chain check (fact 9) is bounded by fdiff count times an O(1) map lookup; nothing breaks first.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-task ownership removes the filter monitor | One monitor acquire per frame removed | low | Checklist item 3: per-endpoint ordered processing (R-mx-006) already serializes accept_frame callers (docs/10#2 S3) |

## Tests and fixtures

Port `Av1DDQualityFilterTest.kt` (constructs the filter directly over a frame map; covers keyframe groups, upscale/downscale windows, and DT switching) and `Av1DDAdaptiveSourceProjectionTest.kt` for the integrated behavior. Fixtures: the tests build AV1 DD packets programmatically; the shared `rtp/` AV1 fixtures serve the integration replay only.

## Open questions

1. Whether `internalTargetDt` (fact 15) was meant to track the last non-suspended DT for faster keyframe switches, and a git-history check should decide if the port keeps the field; until then the port ships the dead branch as a comment. blocked: needs upstream git blame/history for Av1DDQualityFilter.kt — the local clone is too shallow to reach the introduction commit; port ships the dead branch as a comment meanwhile.
