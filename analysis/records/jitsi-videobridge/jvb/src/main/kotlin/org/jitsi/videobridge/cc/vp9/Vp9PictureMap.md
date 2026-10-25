---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt
lang: kt
loc: 274
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
---
## Purpose

A bounded history of the last 500 pictures of one incoming VP9 SSRC, indexed by extended picture ID. It inserts packets, detects stream jumps that require a reset, and answers neighbor queries ("previous/next frame", "previous/next accepted frame", "next base-TL0 frame") that the projection context needs to compute sequence gaps (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt:28-43, 121-139).

## In the system

`Vp9AdaptiveSourceProjectionContext` holds one map per SSRC, created lazily by `insertPacketInMap`, and calls `insertPacket`, the find queries, and `prevFrame`/`nextFrame` during projection walks (Vp9AdaptiveSourceProjectionContext.kt:59, 181-188, 231-255). The map wraps `PictureHistory`, an `ArrayCache<Vp9Picture>` subclass with identity cloning and no internal synchronization; all public methods are `@Synchronized` on the map (Vp9PictureMap.kt:39-40, 72, 121-131, 146-151). `PICTURE_MAP_SIZE = 500` matches the PacketCache default (Vp9PictureMap.kt:142). It is the VP9 analogue of the VP8 `VP8FrameMap` record.

## Behavior notes

1. `insertPacket` returns null for a packet without a picture ID — "all supported browsers should currently be setting it" (Vp9PictureMap.kt:73-79).
2. Large-jump (reset) detection, `isLargeJump`: picture-ID delta above 500; a negative picture-ID delta with a positive timestamp or sequence delta (picture-ID cycle); or a timestamp delta above `500 * 90000 * 2` (two picture-map sizes at 1 fps) (Vp9PictureMap.kt:46-65).
3. On a large jump the history's `PictureIdIndexTracker` is re-based with `resetAt(pictureId)` and the packet starts a fresh picture; the result carries `isReset = true` (Vp9PictureMap.kt:80-84). This is the `resetAt` production call the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]] record cites at Vp9PictureMap.kt:81; the citation is verified.
4. A packet whose picture ID matches an existing picture but whose SSRC or timestamp differs is refused with a warning (two pictures colliding on one 15-bit ID) (Vp9PictureMap.kt:86-106).
5. For an existing matching picture, `validateConsistency` failures are logged but do not drop the packet; `picture.addPacket` decides (Vp9PictureMap.kt:107-113).
6. `PictureHistory` maps the 15-bit picture ID to a monotonic 64-bit index via `PictureIdIndexTracker` (`IntIndexTracker(15)`), so lookups survive picture-ID wraparound (Vp9PictureMap.kt:154; IndexTracker.kt:24).
7. `getIndex` refuses indexes at or below `lastIndex - size` even if the container still holds the item: evicted neighbors would make find queries return bogus data (Vp9PictureMap.kt:167-176).
8. `insert` updates the tracker, wraps the packet in a new `Vp9Picture`, inserts at the index, and maintains `numCached` and `firstIndex`; `discardItem` decrements `numCached` on replacement or eviction (Vp9PictureMap.kt:183-203).
9. Find queries clamp their search window to the intersection of the tracker range and `[firstIndex, lastIndex]` before walking pictures; `findAfter` refuses when the frame's index exceeds `lastIndex` (Vp9PictureMap.kt:205-239).
10. The walk (`doFind`) iterates pictures in order and, within each picture, iterates frames by spatial layer — starting at the query frame's layer ±1 and resetting to the picture's first (forward) or last (backward) layer for every later picture; a `require` guards against infinite loops (Vp9PictureMap.kt:241-273).
11. Predicate queries: `findPrevAcceptedFrame`/`findNextAcceptedFrame` filter on `isAccepted`; `findNextBaseTl0` filters on spatial layer <= 0 and temporal layer <= 0 (Vp9PictureMap.kt:133-139).

## Rust design

`struct Vp9PictureMap { history: PictureHistory }` with `PictureHistory` a ring buffer of `Option<Vp9Picture>` slots of capacity 500 plus `first_index: i64` and the ported `PictureIdIndexTracker` (its record defines the tracker; not re-derived). All methods take `&mut self`; no locks, because the endpoint task owns the map (R-mx-006). The `ArrayCache` base class with identity cloning and `numCached` bookkeeping collapses into the ring buffer itself: `Vec<Option<Vp9Picture>>` with head index, dropping `numCached` (derivable) and the `discardItem` callback. Neighbor predicates become `find_with(frame, dir, pred: impl Fn(&Vp9Frame) -> bool)`. Fact 7's staleness bound and fact 9's window clamps are the load-bearing correctness details; port them exactly and unit-test the clamps at the 500 boundary.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet — one tracker `interpret`, one ring index computation, one slot probe; zero allocations for known pictures; one `Vp9Picture` (plus frame) per new picture; no copies, no syscalls; one map lock per packet upstream, removed by ownership. At 10x scale: 500 pictures x up to 8 frames x ~100 bytes is flat per SSRC; the find walks are bounded by the window and only run per accepted frame.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Ring buffer of `Option<Vp9Picture>` by value instead of `ArrayCache` containers with boxed items | Removes one indirection and the callback bookkeeping per insert/evict | low | Fixed capacity, fixed shape; the generic cache buys nothing here (docs/10#2 S1) |
| Single-task ownership, drop `@Synchronized` | One lock acquire per packet removed | low | Accept path is per-endpoint ordered (R-mx-006); the lock defends against nothing (docs/10#2 S3) |

## Tests and fixtures

No dedicated upstream test; map behavior (reset detection, collision refusal, window clamps, neighbor walks) is exercised through `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt`. That is the written reason for the single indirect `tests_to_port` entry (docs/11 section 3.1 rule 2). Port extra Rust unit tests for fact 2's three jump conditions and fact 7's boundary. No dedicated fixture; the context record's shared VP9 captures cover it.

## Open questions

1. Fact 2's `2 * PICTURE_MAP_SIZE * 90000` timestamp-jump bound assumes ~1 fps as the slowest picture rate. Whether ultra-low-fps screenshare can false-positive a reset. resolved: add the boundary case at port time — with PICTURE_MAP_SIZE entries at 90 kHz, the bound fires only below ~1 fps sustained for the whole map window; record a Rust unit test with a sub-1-fps trace when porting (a static analysis cannot rule out ultra-low-fps screenshare, but the port test pins the boundary either way).
