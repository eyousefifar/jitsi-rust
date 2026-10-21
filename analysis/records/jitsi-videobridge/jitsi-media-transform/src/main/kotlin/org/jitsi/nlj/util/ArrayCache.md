---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt
lang: kt
loc: 277
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, NACK]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
---

## Purpose

Fixed-size ring cache keyed by a monotonically increasing 64-bit index. The backing array is pre-allocated and every slot is reused. The class header names the outgoing RTP packet cache as the main use case (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:27).

## In the system

Three subclasses build on it. `RtpPacketCache` stores sent RTP packets for NACK retransmission (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:119-126). `ResumableStreamRewriter.StreamRewriteHistory` stores accept/drop decisions for sequence-number rewriting with `synchronize = false` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt:114-119). `ClassicTransportCcEngine.PacketDetailTracker` stores per-packet reporting state for transport-cc feedback (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:298-301). Each subclass maps an RTP sequence number to an index through `RtpSequenceIndexTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:27). Upstream unit test: ArrayCacheTest.kt.

## Behavior notes

1. State: one `Container` array of exactly `size` slots, all pre-allocated at construction, plus `head`, the slot index of the item with the highest index; `head == -1` means empty (ArrayCache.kt:40-46, 62-63).
2. All public operations take `synchronized(syncRoot)` when `synchronize` is true, the default (ArrayCache.kt:34, 68-74, 125-135, 163-169, 188-194, 213-219, 239-245).
3. The cache stores copies: `insertItem` clones through `cloneItem` before storing (ArrayCache.kt:33, 107-111). `getContainer` returns a cloned `Container`; pass `shouldCloneItem = false` to get the stored reference (ArrayCache.kt:124-136, 274-275).
4. Slot math: `position(diff) = (head + diff) floorMod size` (ArrayCache.kt:82).
5. Insert rules: first insert lands at slot 0 and sets `head`; an item with `diff <= -size` is too old, increments `numOldInserts`, and is refused; an older item (`diff < 0`) overwrites its slot; a newer item (`diff >= 0`) advances `head` (ArrayCache.kt:84-112).
6. An overwritten slot's item is passed to `discardItem`, a protected hook that defaults to doing nothing (ArrayCache.kt:107, 117).
7. Get rules: return null when `index < 0`, when the cache is empty, when the index is newer than `head`, or when the stored index does not equal the requested one; otherwise return the container (ArrayCache.kt:138-158).
8. `containsIndex` checks membership without cloning (ArrayCache.kt:163-183). `updateTimeAdded` rewrites the timestamp of one stored item, if present (ArrayCache.kt:188-205).
9. `forEachDescending` walks at most `size` slots from `head` downward, skips slots outside the index window `headIndex downTo max(headIndex - size, 1)`, stops when the predicate returns false, and does not clone items; the caller must clone (ArrayCache.kt:207-234).
10. `flush` clears every slot, calls `discardItem` per stored item, and resets `head` to -1 (ArrayCache.kt:239-257).
11. Counters: `numInserts` and `numOldInserts` are plain fields; hits and misses are `AtomicInteger`s so the hit rate stays readable across the lock (ArrayCache.kt:48-57).
12. `getNodeStats` reports size, inserts, old inserts, hits, misses, requests, and `hitRate` through the compound `addRatio` extension (ArrayCache.kt:259-267; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt:46-56).

## Rust design

Port as `struct RingCache<T>` in the `bridge` crate. Plain `&mut self` methods; no interior lock.

- Storage: `slots: Box<[Slot<T>]>` with `Slot { item: Option<T>, index: i64, time_added: i64 }` and `head: Option<usize>`. The `Option` replaces the `-1` sentinels.
- Drop the `synchronize` flag. Upstream needs it because the sent-packet cache is written from the send pipeline and read from the RTCP thread. In the port, the endpoint task owns its caches (R-mx-006), so `&mut self` is enough. Users that keep cross-task access wrap the whole cache in the endpoint actor instead of a per-call lock (docs/07-rust-port-architecture.md#4).
- Drop the `cloneItem` function pointer and the open-class `discardItem` hook. Instead, `insert` returns `Option<T>` (the evicted item) and `flush` returns the drained items. The caller decides what "discard" means: `PacketCache` returns the buffer to the pool; `StreamRewriteHistory` and `PacketDetailTracker` used identity clone and plain drop. This changes no observable behavior.
- Keep two read APIs: `get(index) -> Option<Entry<T>>` where `Entry` clones the item, and `peek(index) -> Option<&T>` for the upstream `shouldCloneItem = false` callers (AudioRedHandler peeks, PacketCache.kt callers clone).
- Keep the counters as plain `u64`; single-owner access needs no atomics. Keep the `NodeStatsBlock` output so stats keys stay identical (R-mx-010).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per operation: upstream allocates one clone per insert and one per cloning get (ArrayCache.kt:108, 155). The structure itself never allocates after construction. With `bytes::Bytes` items the get-clone becomes a refcount bump, not a buffer copy (docs/10#2 S1).
2. Copies: only the deliberate item copies above; the slot array is reused.
3. Locks: one `synchronized` acquire per operation when enabled (ArrayCache.kt:69, 127). Endpoint ownership removes it.
4. Syscalls: none.
5. At 10x scale: memory is fixed at construction; every operation is O(1) except `forEachDescending`, which is O(size). Nothing breaks first.
6. Techniques: S1 (pool-friendly reuse; no per-operation structural allocation) and S3 (ownership removes the lock) below.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `&mut self` ownership instead of per-call `synchronized` | Removes one lock acquire per cached packet and per NACK lookup | low | Per-endpoint ordered processing already serializes these accesses (R-mx-006, docs/10#2 S3) |
| Store packets as `bytes::Bytes` so the mandatory get-clone is a refcount bump | Removes a full buffer copy per retransmission | low | Retransmission correctness needs an independent copy of the header, not of the allocation (docs/10#2 S1) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt` (159 loc). It exercises insert/get through a dummy subclass with a `publicUpdateTimeAdded` shim (ArrayCacheTest.kt:33-38). `ResumableStreamRewriterTest.kt` and `IndexTrackerTest.kt` cover the subclass paths indirectly. No wire fixture needed; this is pure logic.

## Open questions

- The exact overlap rule when an older insert overwrites a slot that a subsequent `get` could still want was not separately unit-tested upstream. Resolve by writing a Rust property test for the slot invariant "index == -1 iff item == null" (ArrayCache.kt:228) before relying on it.
