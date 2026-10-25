---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java
lang: java
loc: 400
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
perf_items: 2
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
---
## Purpose

A bounded history of recent VP8 frames of one incoming SSRC, indexed by 15-bit extended picture ID. It groups arriving packets into `VP8Frame`s, detects stream resets and picture-ID wrap cycles, and answers neighbor queries ("next accepted frame", "previous TL0 frame") that the projection engine needs to renumber output. All methods are `synchronized` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java:54-227).

## In the system

`VP8AdaptiveSourceProjectionContext` owns one `VP8FrameMap` per incoming SSRC in a `HashMap`, created with `computeIfAbsent` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java:49-50, 102-110). It calls `insertPacket` on every packet in `accept` (VP8AdaptiveSourceProjectionContext.java:272), `findFrame` during rewrite (VP8AdaptiveSourceProjectionContext.java:90-97, 690), and the `nextFrame`/`prevFrame`/`findNextTl0`/`findNextAcceptedFrame`/`findPrevAcceptedFrame` helpers while creating projections (VP8AdaptiveSourceProjectionContext.java:115-170, 585-595).

This is the picture-ID half of the R-mx-007 projection rules: docs/02-media-plane.md#4.4 and docs/07-rust-port-architecture.md#3.3 treat the projection engine as pure logic to port faithfully.

## Behavior notes

1. Map capacity is `FRAME_MAP_SIZE = 500`, chosen to match the `PacketCache` default size (VP8FrameMap.java:36).
2. `findFrame` maps the packet's picture ID to a monotonic index via `PictureIdIndexTracker` and reads that index from an `ArrayCache`-backed ring (VP8FrameMap.java:54-57, 286-310; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:23-24).
3. `insertPacket` returns `null` when the packet has no picture ID (`-1`). All supported browsers set one; `Vp8Parser` logs the absence (VP8FrameMap.java:129-136).
4. `isLargeJump` triggers a reset when: picture-ID delta exceeds `FRAME_MAP_SIZE`; a negative picture-ID delta comes with a positive timestamp or sequence delta (wrap cycle); or the timestamp delta exceeds `FRAME_MAP_SIZE * 90000 * 2` (about two map sizes at 1 fps) (VP8FrameMap.java:83-120).
5. On a large jump the tracker is `resetAt(pictureId)` — forced to treat the packet as newest, incrementing the rollover counter — a fresh `VP8Frame` is inserted, and the result carries `reset=true` (VP8FrameMap.java:138-150; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:143-152).
6. A packet that maps to an existing frame with mismatched SSRC/timestamp is refused with a warn log and `null` result, never merged (VP8FrameMap.java:152-174; `matchesFrame` is SSRC plus timestamp equality in VP8Frame.java:330-333).
7. Packets appended to an existing frame go through `doFrameInsert`: `validateConsistency` warnings are logged but never block the insert (VP8FrameMap.java:66-80).
8. A brand-new picture ID creates a `VP8Frame` and returns `newFrame=true, reset=false`; `FrameHistory.insert` refuses out-of-window indices by returning false, which surfaces as `null` to the caller (VP8FrameMap.java:178-186, 318-331).
9. `getIndex` deliberately returns null for indices at or older than `lastIndex - size`, even if still cached, because neighbors of such frames may already be evicted and findBefore/findAfter would lie (VP8FrameMap.java:295-310).
10. `findBefore` scans downward from `min(index - 1, lastIndex)` to `max(lastIndex - size, firstIndex - 1)`; `findAfter` scans upward from `max(index + 1, max(lastIndex - size + 1, firstIndex))` and returns null when the frame is already the newest (VP8FrameMap.java:342-378).
11. `doFind` guards its loop bounds and throws `IllegalArgumentException` rather than looping forever; the scan tests the predicate only on non-null frames (VP8FrameMap.java:380-398).
12. `FrameHistory` tracks `numCached` and `firstIndex` itself; `ArrayCache.discardItem` is overridden to decrement the count on eviction (VP8FrameMap.java:278-279, 318-340).
13. `FrameHistory` is constructed with `synchronize=false` — the outer `VP8FrameMap` `synchronized` methods provide the locking (VP8FrameMap.java:271-277; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:31).

## Rust design

`struct Vp8FrameMap { history: FrameHistory }` plus `struct FrameHistory { ring: ArrayCachePort<Vp8Frame>, first_index: i64, num_cached: usize, tracker: PictureIdIndexTracker }`. The `ArrayCache` port already exists as a record ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]); reuse it rather than re-deriving the ring.

Ownership: one map per (SSRC, projection context), owned by the endpoint's projection task. Upstream locks every method because the projection context is called from the endpoint pipeline while RTCP rewrite touches the same maps; in Rust the whole `VP8AdaptiveSourceProjectionContext` runs on one ordered endpoint task (R-mx-006), so the mutex disappears. Keep `&mut self` methods.

`FrameInsertionResult { frame: Vp8Frame, new_frame: bool, reset: bool }` returned by value; the `null` outcomes become `Option<FrameInsertionResult>`. The `IllegalStateException` on tracker inconsistency (VP8FrameMap.java:159-162) becomes a typed error or a debug assertion; it indicates a broken `PictureIdIndexTracker`, not bad input.

No async, no I/O, no clock reads (the `Clock` passed to `ArrayCache` is only for stats timestamps). Pure logic; golden tests only.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: one `VP8Frame` allocation per new picture ID (VP8FrameMap.java:142, 178) and one `FrameInsertionResult` per insert (VP8FrameMap.java:79, 149, 185). `ArrayCache` containers are pre-allocated. Frame and result can be by-value or pooled; zero heap on the steady path is reachable but not required.
2. Copies: none. Only metadata is stored; packet buffers stay in the pipeline pool.
3. Locks per item: one `synchronized` acquire per packet insert plus one per neighbor query (VP8FrameMap.java:54-227). Under single-task ownership these become plain calls.
4. Syscalls: none.
5. At 10x scale: memory is bounded per SSRC (500 frames); with 3 simulcast layers per endpoint and 100 endpoints that is 300 maps of 500 slots. Lookup is O(1); neighbor scans are O(window) and only run on new-frame projection. Nothing breaks first.
6. Techniques: S1 (pre-allocated ring, no per-packet heap) and S3 (ownership replaces locks).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store `FrameInsertionResult` fields inline (return small struct by value, no boxing) | Removes one allocation per inserted packet on the video path | low | Fixed-shape data returned every packet; heap churn is pure waste (docs/10#2 S1) |
| Drop per-method mutex by owning the map in the endpoint's ordered projection task | Removes one lock acquire per video packet and per neighbor scan | low | R-mx-006 already serializes projection work per endpoint; the lock defends against nothing (docs/10#2 S3) |

## Tests and fixtures

Port `jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java`. It exercises this map through the context: in-order and out-of-order traces, filtered layers, delayed and partial keyframes, two-stream switching, large dropouts, and huge frames (VP8AdaptiveSourceProjectionTest.java:41-962). No dedicated `VP8FrameMap` unit test exists upstream (`jvb/src/test` contains only the projection test in the vp8 package — verified by listing the test package). A pure-logic port needs no wire fixture; acceptance is the projection test suite passing.

## Open questions

1. The `resetAt` path (fact 5) increments the rollover counter even when the new picture ID is newer in the raw 15-bit space; whether any client picture-ID restart can mis-classify as "large jump" depends on `VpxUtils.getExtendedPictureIdDelta` behavior at the ±2^14 boundary. resolved: the wrap is exclusive at ±2^14 — `getExtendedPictureIdDelta` adjusts only when `diff < -(1 shl 14)` or `diff > (1 shl 14)`, so a delta of exactly ±16384 keeps its raw value (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt:40-47); a picture-ID restart with a small positive delta never misclassifies (positive delta < 500 = FRAME_MAP_SIZE, VP8FrameMap.java:36, 91-94), while a delta beyond +2^14 wraps negative and is then classified via the timestamp/sequence checks (VP8FrameMap.java:97-110); the port test should pin diff == ±2^14 exactly (no wrap).
2. `numCached`/`size()` is used only in debug state (VP8AdaptiveSourceProjectionContext.java:723). resolved: confirmed debug-only — the sole outside consumer is the `vp8FrameMaps` debug-state array (VP8AdaptiveSourceProjectionContext.java:718-725; grep of jvb/src/main finds no other caller of `size()`/`numCached`), so the Rust port can keep it as a debug counter only.
