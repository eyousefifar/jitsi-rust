---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java
lang: java
loc: 387
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007, R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt]]"
---
## Purpose

Decides, per new VP8 frame, whether the bridge will project it, based on the target quality index and the simulcast layer the frame belongs to. It drives encoding switches through keyframe acceptance with a 300 ms keyframe-group window, and filters non-keyframes by temporal layer while a switch is pending. Package-private, thread-safe via `synchronized` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java:36-116).

## In the system

`VP8AdaptiveSourceProjectionContext` owns exactly one instance (VP8AdaptiveSourceProjectionContext.java:56, 83) and calls `acceptFrame` for every new frame in `accept` (VP8AdaptiveSourceProjectionContext.java:299-301), reads `needsKeyframe()` both directly and through `needsKeyframe()` (VP8AdaptiveSourceProjectionContext.java:606-619), and includes `getDebugState()` in its debug output (VP8AdaptiveSourceProjectionContext.java:727). The `targetIndex` argument originates from the receiver-constraint/allocation path in `BitrateController`; this file decodes it with `RtpLayerDesc.getEidFromIndex` (`index shr 6`) and `getTidFromIndex` (`index and 0x7`) (VP8QualityFilter.java:124-127; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:255, 269).

This is the decision half of R-mx-007: which frames enter the projection (docs/02-media-plane.md#4.4). Wrong decisions here produce frozen video or keyframe storms, so the port must be exact.

## Behavior notes

1. State: `mostRecentKeyframeGroupArrivalTime` (null initially), `needsKeyframe`, `internalEncodingIdTarget` (start `SUSPENDED_ENCODING_ID = -1`), `currentEncodingId` (start -1) (VP8QualityFilter.java:48-86).
2. When the external encoding target differs from the internal one, the internal target updates, and any non-negative new target sets `needsKeyframe = true` (VP8QualityFilter.java:129-138).
3. A negative target encoding or temporal target suspends forwarding immediately (`currentEncodingId = -1`, return false); resuming later requires a keyframe (VP8QualityFilter.java:140-147).
4. Frames without temporal scalability (temporal layer -1) are treated as temporal layer 0 (VP8QualityFilter.java:149-156).
5. Keyframes go to `acceptKeyframe`; all other frames follow the current-encoding branch, or return false while suspended (VP8QualityFilter.java:158-216).
6. Non-keyframe branch, first check: if out of the switching phase and a switch looks possible, `needsKeyframe = true`. Upstream's comment attributes this to "rogue" base-layer keyframes that already switched the bridge to a lower layer (VP8QualityFilter.java:164-177).
7. Non-keyframes of any encoding other than `currentEncodingId` are dropped; only the current encoding can flow between keyframes (VP8QualityFilter.java:179-183).
8. Pending downscale (`currentEncodingId > target`): accept only temporal layer 0, reducing frame rate until the switch (VP8QualityFilter.java:188-193). Pending upscale (`currentEncodingId < target`): accept everything (VP8QualityFilter.java:194-198). At target: accept `temporalLayer <= externalTemporalLayerIdTarget` (VP8QualityFilter.java:199-204).
9. `isOutOfSwitchingPhase` returns false when `receivedTime` is null, true when no keyframe group was ever seen, and true once more than `MIN_KEY_FRAME_WAIT` (300 ms) passed since the group's first keyframe (VP8QualityFilter.java:226-239, 45-48).
10. `isPossibleToSwitch` is false for unresolved encodings (-1), true when upscaling toward the internal target (`encodingId > currentEncodingId && currentEncodingId < internalEncodingIdTarget`), true when downscaling toward it (`encodingId < currentEncodingId && currentEncodingId > internalEncodingIdTarget`), false otherwise (VP8QualityFilter.java:245-269).
11. `acceptKeyframe` rejects negative encoding IDs with an error log (VP8QualityFilter.java:288-294), then clears `needsKeyframe` regardless of outcome: any keyframe fulfills the request (VP8QualityFilter.java:300-302).
12. First keyframe of a group (out of switching phase): the arrival time is recorded, and the keyframe is accepted only when `encodingIdOfKeyframe <= internalEncodingIdTarget` — a high-quality keyframe is skipped because a lower-quality one must follow shortly (VP8QualityFilter.java:304-329).
13. Subsequent keyframes within the 300 ms window: accepted when they move toward the target — upscale (`currentEncodingId <= kf <= target`) or downscale (`kf <= target < currentEncodingId`) — updating `currentEncodingId`; otherwise dropped (VP8QualityFilter.java:331-361).
14. `getDebugState` reads the four fields without synchronization, by design, for debug output only (VP8QualityFilter.java:368-386).

## Rust design

`struct Vp8QualityFilter { most_recent_keyframe_group_arrival: Option<Instant>, needs_keyframe: bool, internal_encoding_target: i32, current_encoding_id: i32 }`, constant `MIN_KEY_FRAME_WAIT = Duration::from_millis(300)`. Plain `&mut self` methods; no async, no I/O, no allocation. Owned by the same endpoint projection task as the frame maps, so the `synchronized` keywords vanish (R-mx-006). The upstream comment itself says there is "no practical need" for them (VP8QualityFilter.java:105-107, 275-277).

Encode/decode of the layer index stays in the shared `RtpLayerDesc` port (`eid = index >> 6`, `tid = index & 0x7`); this struct consumes `(eid, tid)` already split, or calls the shared helpers — but the semantics of fact 2's `-1` suspended encoding must remain distinguishable from layer 0.

`accept_frame(&mut self, frame: &Vp8Frame, incoming_encoding: i32, target_index: i32, received_time: Option<Instant>) -> bool` ports facts 2 to 13 line by line. `needs_keyframe()` and `debug_state()` are simple accessors. The debug state serializes with `serde_json::Value` or a typed struct; it is diagnostics-only and must not gate on lock state.

Nothing here is safe to "improve": the 300 ms window, the skip-first-high-quality-keyframe rule, and the pending-downscale layer-0 filter are all receiver-visible timing behavior. Port exactly; verify with the projection tests.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per frame: zero upstream (integer and instant arithmetic only, VP8QualityFilter.java:116-217). The port must also be zero-alloc.
2. Copies: none. Operates on frame metadata, never packet bytes.
3. Locks per item: one `synchronized` acquire per frame (`acceptFrame`, VP8QualityFilter.java:116). Ownership removes it.
4. Syscalls: none. Note `Instant.now()` is not called here; receive time arrives as a parameter (VP8QualityFilter.java:119).
5. At 10x scale: per-frame decision cost is a handful of comparisons. 3 encodings x 30 fps x 100 receivers is negligible. Nothing breaks.
6. Techniques: none of section 2/3/4 applies beyond S3's ownership rule. The one relevant item is keeping the per-frame decision allocation-free and lock-free.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the monitor with single-task ownership (`&mut self`) | Removes one lock acquire per video frame | low | R-mx-006 orders projection work per endpoint; upstream's own comment says synchronization is unneeded (VP8QualityFilter.java:105-107) |

## Tests and fixtures

Port `jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java`. Its filtered and switching cases pin this filter's behavior end to end: `filteredProjectionTest`, `filteredOutOfOrderTest`, `twoStreamsSwitchingTest`, `temporalLayerSwitchingTest`, and the delayed-keyframe cases (VP8AdaptiveSourceProjectionTest.java:306-808). No dedicated `VP8QualityFilter` unit test exists upstream (only the projection test exists in the vp8 test package — verified by listing the test package). No fixtures needed; the test generates its own VP8 streams.

## Open questions

1. The 300 ms `MIN_KEY_FRAME_WAIT` is documented as the default media-engine keyframe cadence (VP8QualityFilter.java:45-48). Whether any deployment tunes it via a different mechanism. resolved: it is not tunable — `MIN_KEY_FRAME_WAIT` is a `private static final Duration.ofMillis(300)` (VP8QualityFilter.java:48, consumed at :238) and no config class or reference.conf key exposes a keyframe-wait override (grep of jvb config classes and both reference.conf files), so the port hard-codes it like upstream.
2. Fact 6's rogue-keyframe handling sets `needsKeyframe` but does not change `currentEncodingId` mid-stream; the recovery depends on the next keyframe group. A trace-level test of that exact sequence (base-layer keyframe then higher-layer packets) should be added when porting, since upstream's test suite may not isolate it. resolved: recorded as a port task — add the sequence test when porting; upstream has no dedicated VP8QualityFilter test (only the projection test exists in the vp8 test package), so the exact rogue-keyframe sequence is unpinned upstream.
