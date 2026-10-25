---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt
lang: kt
loc: 246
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
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
---
## Purpose

A bounded history of recent `Av1DDFrame`s of one incoming SSRC, keyed by unwrapped AV1 frame number. It inserts packets into frames, detects stream resets (large jumps), and answers neighbor queries ("previous/next frame", "previous/next accepted frame") that the projection engine uses to compute sequence-number gaps. AV1 analogue of `VP8FrameMap`.

## In the system

`Av1DDAdaptiveSourceProjectionContext` holds one per SSRC in `av1FrameMaps` and drives every operation: `insertPacketInMap` (get-or-create plus insert), `lookupAv1Frame`, `prevFrame`/`nextFrame`, `findPrevAcceptedFrame`/`findNextAcceptedFrame`, and `haveSubsequentNonAcceptedChain` via `nextFrameWith` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:53-59, 178-205, 262-279). `Av1DDQualityFilter` reads `getIndex` to check fdiff dependencies (Av1DDQualityFilter.kt:214-223). Storage is `FrameHistory`, an `ArrayCache<Av1DDFrame>` ring of `FRAME_MAP_SIZE = 500` plus an `RtpSequenceIndexTracker` that unwraps 16-bit frame numbers (Av1DDFrameMap.kt:130-143; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt).

## Behavior notes

1. `insertPacket` first tests `isLargeJump`; on a jump it resets the index tracker at the packet's frame number, inserts, and flags `isReset = true` (Av1DDFrameMap.kt:57-66).
2. `isLargeJump` is true when: frame-number delta > 500; or negative delta with a positive timestamp delta (frame numbers wrapped) or a newer RTP sequence; or timestamp delta > 500 * 90000 * 2 (docs comment: twice the map size at 1 fps) (Av1DDFrameMap.kt:31-50).
3. If the frame number maps to an existing frame, the packet must `matchesFrame`; otherwise the insert fails with a warning describing the collision (same frame id, different ssrc/timestamp) and returns null, which the context treats as "do not accept" (Av1DDFrameMap.kt:67-96; Av1DDAdaptiveSourceProjectionContext.kt:90-92).
4. Consistency violations inside an existing frame are caught from `validateConsistency` and only logged; the packet is still added (Av1DDFrameMap.kt:88-95).
5. `FrameHistory.getIndex` refuses indexes at or older than `lastIndex - size` even if the container still holds the frame, because neighbors may already be evicted (Av1DDFrameMap.kt:156-165).
6. `findBefore` scans from `index - 1` down to `max(lastIndex - size, firstIndex - 1)`; `findAfter` scans from `max(index + 1, lastIndex - size + 1, firstIndex)` to `lastIndex`; both are linear over at most 500 slots (Av1DDFrameMap.kt:195-217).
7. `numCached` counts live frames via insert/discard callbacks; `firstIndex` tracks the oldest inserted index so backward scans stop at evicted territory (Av1DDFrameMap.kt:141-143, 171-193).
8. `PacketInsertionResult` reports the frame, whether it was new, and whether the insert triggered a reset (Av1DDFrameMap.kt:239-246).
9. All public mutators and navigations are `@Synchronized` (Av1DDFrameMap.kt:24, 57, 104-124).

## Rust design

`struct Av1DdFrameMap { history: FrameHistory }` where `FrameHistory` is a fixed 500-slot ring `[Option<Av1DdFrame>; 500]` addressed by `index % 500` after bounds check (fact 5), plus `RtpSequenceIndexTracker` (its own module, same as the parser record), `num_cached`, `first_index`. Return `Result<InsertionResult, Collision>` so fact 3's warn-and-null becomes a typed error the context maps to "drop". The `@Synchronized` methods vanish: the map is owned by the projection context inside one ordered endpoint task (R-mx-006). Keep `insertFrame` visible only under `#[cfg(test)]` like upstream's internal marker. Port `ArrayCache` semantics (ring eviction, `discardItem`) inline rather than as a generic class; this map is the only AV1 user.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — one `Av1DDFrame` per new frame plus the `ArrayCache` container per insert (upstream boxes each item); copies — none beyond the frame's own raw-descriptor copy; locks — every operation takes the monitor (fact 9); syscalls — none; at 10x — per-SSRC memory is 500 frames; the linear neighbor scans (fact 6) are the first cost when long unaccepted runs separate accepted frames.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed ring with frames by value; no container allocation per insert | One heap allocation per frame removed on the video path | low | Checklist item 1: fixed-capacity, fixed-shape history is the textbook pool case (docs/10#2 S1) |
| Drop `@Synchronized` via single-task ownership | Removes one monitor acquire/release per packet and per neighbor step | low | Checklist item 3: ordered per-endpoint processing (R-mx-006) already serializes all callers; the lock defends against nothing (docs/10#2 S3) |

## Tests and fixtures

Port `Av1DDAdaptiveSourceProjectionTest.kt`; its reset, resumption, and reorder scenarios exercise facts 1-2 and 5-6 through the real context. Add a focused unit test for `isLargeJump` edge values (delta 501, wraparound, 1 fps threshold) since upstream covers them only indirectly.

## Open questions

1. Upstream `ArrayCache` is in jitsi-media-transform and shared with VP8; whether its `insertItem` returns false on any path other than a too-old index. resolved: false only on too-old — `doInsert` returns false solely for `diff <= -size` (the too-old branch, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:92-95); every other path stores the item (discarding an occupant if present) and returns true (ArrayCache.kt:104-111), so the Rust ring's only failure mode is the too-old insert.
