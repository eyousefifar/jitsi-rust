---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java
lang: java
loc: 420
kind: source
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-ar-003]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---
## Purpose

One size class of the bridge buffer pool. It holds eight independent partitions, each a
queue of fixed-size buffers. Requests and returns pick a random partition, which spreads
lock contention across queues. Each partition also keeps low-overhead rate and allocation
statistics.

## In the system

Only `ByteBufferPool` constructs this class: three instances sized 220, 775, and 1500 bytes
(jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:45-63).
It is package-private, so all packet-path traffic reaches it through `ByteBufferPool`.
It owns the invariant: a buffer in a partition's queue is at least the class's
`defaultBufferSize` bytes, and `storedBytes` tracks the bytes parked in the pool.

## Behavior notes

1. Eight partitions, each pre-filled with ten buffers of `defaultBufferSize` at
   construction (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:43-48,63,78-87).
2. `getBuffer(size)` polls a random partition's `LinkedBlockingQueue`; on an empty queue it
   allocates `max(defaultBufferSize, requiredSize)` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:99-112,287-302).
3. If the polled buffer is smaller than required, the code re-offers it only when
   `buf.length >= defaultBufferSize`; otherwise it discards it (with a stats counter) so a
   small buffer cannot clog the pool, then allocates a fresh one
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:309-340).
4. `returnBuffer` refuses (drops) buffers smaller than `defaultBufferSize` because
   `ACCEPT_SMALL_BUFFERS = false`; larger buffers are offered back
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:53,354-385).
5. Each partition counts requests, returns, allocations (empty-pool vs wrong-size),
   no-allocation hits, small returns, large requests, small discards, and stored bytes, plus
   10-second request/return `RateTracker`s; the class comment says this overhead is low
   enough for production (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:66-70,202-265,289-297,356-360,390-418).
6. Random partition choice uses `ThreadLocalRandom.current().nextInt(8)` per operation
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java:101-104).

## Rust design

Port as `Pool<const N: usize>`-style or a plain struct with `Vec<Mutex<Vec<BytesMut>>>`
partitions inside the shared `buffer_pool` module (see the `ByteBufferPool` record). Each
partition stays a bounded `Mutex<VecDeque>`; the port can shrink the partition count to the
worker count because Rust workers are pinned, unlike Java's unbounded cached threads.
Behavior parity points: pre-fill 10 buffers per partition, allocate `max(default, required)`
on empty, discard sub-default-size buffers on both return (fact 4) and wrong-size get
(fact 3), and keep `storedBytes` and the allocation counters as `AtomicU64`s behind a
feature or config flag. Random partition choice becomes a cheap per-thread counter (round
robin) — this preserves the contention-spreading goal of fact 6 with less overhead.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Round-robin or thread-local partition selection instead of `ThreadLocalRandom` per op | Removes one RNG call per packet op; same contention spread | low | Checklist 3: partition pick runs per packet twice (get + return); a counter is cheaper than an RNG |
| Lock-free `ArrayQueue` (crossbeam) per partition instead of `LinkedBlockingQueue` | One CAS instead of a lock+condvar per packet op | low | Checklist 3: pool poll/offer sits directly on the per-packet path; a bounded queue matches the pre-filled design (R-ar-003) |

Checklist 5: at 10x scale the partitions themselves never contend more because selection is
random; the break point is queue memory growth if callers leak buffers, which the stored-bytes
statistic exposes.

## Tests and fixtures

No upstream test targets this class (grep found none under `jvb/src/test`). Decision `port`
with a written reason per docs/11 3.1 rule 2: the port gets unit tests for the four
behaviors in facts 2 to 4 (empty-pool allocation, wrong-size re-offer vs discard,
small-return drop, partition spread). Fixture: none needed.

## Open questions

- Upstream never resets `enableStatistics` per partition after `ByteBufferPool` toggles it
  (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:275-281
  does fan out, so this is consistent). Verified; no open question. none.
