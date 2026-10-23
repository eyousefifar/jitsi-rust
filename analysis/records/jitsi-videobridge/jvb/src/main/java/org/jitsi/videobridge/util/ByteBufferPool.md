---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java
lang: java
loc: 327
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/PartitionedByteBufferPool.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---
## Purpose

The bridge-wide pool of reusable `byte[]` buffers. It routes each request to one of three
size-segmented `PartitionedByteBufferPool`s and allocates from the JVM only for oversized
requests. It also offers optional statistics and double-return bookkeeping for debugging.

## In the system

`Main.setupBufferPools()` wires this class as the backing store of all three library buffer
pools (rtp, nlj, ice4j) at process start (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:259-274).
Per-packet users call `getBuffer`/`returnBuffer` directly: `Endpoint` on the forwarding path
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:619,850,1249),
`Conference` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:1434,1762),
`Relay`, `IceTransport`, and `Exporter`. The REST debug endpoint toggles statistics and
bookkeeping at runtime (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java:116-119,285).
It owns the invariant: every pooled buffer is at least `T3` (1500) bytes unless it was
requested smaller, and a returned buffer goes back to the pool matching its length.

## Behavior notes

1. Buffers are segmented by three static thresholds: T1=220, T2=775, T3=1500 bytes; the
   comment says the values minimize memory for a real conference trace and finer segmentation
   gave only marginal gains (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:38-63).
2. `getBuffer(size)` picks pool1/2/3 by threshold; requests above T3 allocate a plain
   `byte[size]` and increment `numLargeRequests` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:135-169).
3. `returnBuffer(buf)` routes by `buf.length` to the same thresholds. A buffer longer than
   T3 is never pooled; it logs a warning instead (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:213-230).
4. Optional statistics are three `LongAdder` counters (requests, large requests, returns),
   off by default (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:86-107,275-281).
5. Optional bookkeeping tracks every outstanding and returned buffer identity plus a
   per-buffer event timeline with allocation stack traces, and logs an error on a double
   return or a foreign return (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:70-81,161-211). It is expensive and off by default.
6. `getStatsJson()` reports request/return/allocation counts, allocation percent, stored
   bytes, and per-pool stats (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/ByteBufferPool.java:236-269).

## Rust design

Port as a `buffer_pool` module in `crates/bridge`. The Rust pool hands out `bytes::BytesMut`
handles instead of raw `byte[]`; ownership is explicit, so the double-return bookkeeping of
fact 5 becomes a debug_assert or a `tracing::error` in the return path, not an identity map.
Keep the three sizing classes (220/775/1500) and the oversize fallback. Build each class on
the shared `PartitionedByteBufferPool` port (see its record). Statistics counters map to
`AtomicU64` plus the existing `metrics` facade. The Java class-level statics become one
`OnceLock<Pool>` global, installed by the equivalent of `setupBufferPools` with the same
headroom constants.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Thread-local free lists per sizing class, with the partitioned pool as the cross-thread fallback | Fewer atomic queue ops per packet | low | Checklist 3: one synchronized queue offer/poll per packet today; a thread-local hit removes it from the hot path |
| Keep the 220/775/1500 classes and drop the debug bookkeeping paths from release builds | Smaller memory footprint, no bookkeeping branching | low | Checklist 1: zero allocations per packet in steady state is the goal (R-ar-003); the classes cut wasted bytes per buffer |

Checklist 5: at 10x scale the first thing that breaks is lock contention on the partition
queues; the partitioning (fact 1 of the partition record) is the mitigation.

## Tests and fixtures

No upstream test targets this class (no `ByteBufferPoolTest` exists under `jvb/src/test`;
grep verified). Decision `port` needs a reason per docs/11 3.1 rule 2: the port gets a unit
test instead — get/return round-trips per sizing class, oversize fallback, small-buffer
discard behavior, and a double-return detection test. Fixture: none needed.

## Open questions

- Whether ice4j's `BufferPool` headroom contract (`BYTES_TO_LEAVE_AT_START/END`) must move
  into this pool's port or stay at the call site. Resolve when porting the single-port UDP
  listener (R-mx-008) against Main.kt:259-274.
