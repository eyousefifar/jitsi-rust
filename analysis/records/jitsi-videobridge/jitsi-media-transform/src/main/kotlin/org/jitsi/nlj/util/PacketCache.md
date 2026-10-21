---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt
lang: kt
loc: 205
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
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
---

## Purpose

Two classes in one file. `PacketCache` keeps a per-SSRC sent-packet cache for one endpoint. `RtpPacketCache` is the per-SSRC ring that `ArrayCache` plus `RtpSequenceIndexTracker` implement. The pair backs NACK retransmission and RTP probing padding.

## In the system

The send path owns the cache: `RtpSenderImpl` creates a `PacketCacher` node (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:139), puts it in the outgoing pipeline (RtpSenderImpl.kt:175), and hands `outgoingPacketCache.getPacketCache()` to the `NackHandler` (RtpSenderImpl.kt:196) and to `ProbingDataSender` (RtpSenderImpl.kt:236). `PacketCacher` inserts every forwarded packet and stops/flushes at shutdown (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt:23-30, 36, 40). `NackHandler` serves NACKs from it: `get(ssrc, missingSeqNum)`, then `updateTimestamp`, and it returns the container copy's buffer to the pool when done (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt:66-78). `ProbingDataSender.getMany` pulls padding packets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt:147). Separately, `AudioRedHandler` uses a tiny `RtpPacketCache(20)` directly for audio RED redundancy (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:124, 145, 207, 254).

## Behavior notes

1. `PacketCache` constructor: a packet predicate (default "is a `VideoRtpPacket`") and a per-SSRC size (default 500) (PacketCache.kt:28-37).
2. Per-SSRC storage is a `Collections.synchronizedMap` over a `LinkedHashMap` with `accessOrder = true`, so iteration order is access order (PacketCache.kt:38-49).
3. `getCache(ssrc)` creates the per-SSRC ring on demand, refreshes its last-access time, then runs expiry (PacketCache.kt:53-56).
4. Expiry walks the map in access order, flushes and removes caches idle for at least `MAX_CACHE_LIFETIME_MILLIS = 15000`, and stops at the first live cache (PacketCache.kt:58-71, 111-113).
5. `insert` is a no-op once `stopped`, applies the predicate, then inserts a copy into the SSRC ring (PacketCache.kt:76).
6. Reads: `get(ssrc, seq)` returns a cloned container; `getMany(ssrc, numBytes)` returns clones of the newest packets that fit in a byte budget; `updateTimestamp` refreshes a stored packet's cache time without re-inserting, which the doc calls the cheap path for retransmissions (PacketCache.kt:78-94).
7. `stop()` sets `stopped` and flushes every SSRC ring; `getNodeStats` aggregates the per-SSRC blocks under one lock (PacketCache.kt:96-109).
8. `RtpPacketCache` extends `ArrayCache<RtpPacket>` with `cloneItem = RtpPacket::clone` and default synchronization (PacketCache.kt:119-126).
9. `discardItem` returns an evicted packet's buffer to `BufferPool`, which is where cached buffers recycle (PacketCache.kt:132-134).
10. `lastAccessMillis` only moves forward: `setLastAccess` takes the cache lock and keeps the newer value (PacketCache.kt:127-128, 136-151).
11. Sequence handling: `insert` maps the RTP sequence through `RtpSequenceIndexTracker.update`; `get`, `peek`, `contains`, and `updateTimestamp` use `interpret` so that NACK queries cannot desync the rollover counter; a negative index (possible before the first insert) reads as a miss (PacketCache.kt:130, 156-165, 170-187).
12. `getMany` walks newest-to-oldest, clones each packet that fits the remaining budget, and stops at the first packet that does not (PacketCache.kt:189-204).

## Rust design

Port both classes into the `bridge` crate as `PacketCache` (per-endpoint) and `SentRtpCache` (per-SSRC).

- `PacketCache { rings: HashMap<u32, SentRtpCache>, stopped: bool }` with `&mut self` methods. The endpoint task owns it (R-mx-006); the synchronized map disappears because the NACK handler, the send pipeline, and the prober all become messages handled by the same endpoint actor (docs/07-rust-port-architecture.md#4).
- `SentRtpCache { ring: RingCache<CachedPacket>, tracker: RtpSequenceIndexTracker, last_access_ms: i64 }` reuses the `ArrayCache` port (see that record). Keep the `interpret`-versus-`update` split of fact 11 exactly; it prevents NACK-driven ROC desync.
- Expiry: keep the 15 s lifetime (fact 4). With the map gone, maintain an access-ordered `VecDeque<u32>` of SSRCs moved to the back on access, and pop expired from the front — the same amortized cost as upstream's access-order walk. Iterate-all also works at this map size; pick after profiling.
- `CachedPacket { bytes: Bytes, length: usize, ... }`: the mandatory copy on insert/get becomes a `Bytes` refcount clone (docs/10#2 S1). A retransmission that must edit a header promotes to `BytesMut` first (copy-on-write), which preserves the sent original in the cache — matching upstream, where the retransmit path clones before rewriting (NackHandler.md).
- Buffer recycling: evicted and flushed entries drop their `Bytes`, and the pool handle's `Drop` returns them (fact 9; see the BufferPool record). No manual `returnBuffer` calls remain.
- Constants stay observable: per-SSRC capacity 500 and the 15000 ms lifetime (facts 1, 4). Both are candidates for config keys during the config port; record the mapping then.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: upstream allocates one full packet clone per inserted sent packet and one per NACK hit (insert clone PacketCache.kt:76, 179-181 via ArrayCache.kt:108; stats-line cite PacketCache.kt:108 via ArrayCache.kt:108, and PacketCache.kt:82 via ArrayCache.kt:155). With `Bytes` these become refcount bumps; true zero-copy is impossible here because the cache must outlive the original's reuse.
2. Copies: the clone in item 1 is the only one; the ring reuses slots (ArrayCache record).
3. Locks: one synchronized-map operation plus one ring lock per insert, hit, and touch (PacketCache.kt:53-56). Endpoint ownership removes all three.
4. Syscalls: none.
5. At 10x scale: memory = SSRCs x 500 packets x packet size per endpoint; bounded by the 15 s expiry for idle SSRCs (fact 4). The first thing to break is memory if expiry regresses — keep it under test.
6. Techniques: S1 (pooled `Bytes` handles, no full-buffer clones) and S3 (ownership replaces the two locks).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Bytes` handles for cached packets | Removes a full buffer copy per forwarded video packet and per NACK retransmission | low | Refcounted handles give cache-and-retransmit semantics without duplicating payloads (docs/10#2 S1) |
| Endpoint-actor ownership, no synchronized map | Removes one map lock and one ring lock per cached packet | low | All users already run on the endpoint's ordered path (R-mx-006, docs/10#2 S3) |

## Tests and fixtures

No dedicated upstream test file exists for PacketCache.kt (verified by directory listing of `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util`, 2026-10-20); `decision: port` therefore lists no test. Acceptance instead: port the `ArrayCacheTest` behaviors (see ArrayCache record), then add Rust tests for (a) NACK hit after wraparound via `interpret` (fact 11), (b) expiry removing idle SSRCs at 15 s (fact 4), (c) `getMany` byte-budget walk (fact 12), and (d) `stop` refusing inserts and flushing (fact 7). A replayed pcap with a NACK exchange would make a good `fixtures/rtp/` entry later.

## Open questions

- The exact headroom behavior of `RtpPacket::clone` (does the cloned array keep `BYTES_TO_LEAVE_AT_START_OF_PACKET` headroom?) lives in the `rtp` module and is `unverified` here. Resolve when the `RtpPacket` record is written; it decides whether `CachedPacket` needs headroom reserved.
