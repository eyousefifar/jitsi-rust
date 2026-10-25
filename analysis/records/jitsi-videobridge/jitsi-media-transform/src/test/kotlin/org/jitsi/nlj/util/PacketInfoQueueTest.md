---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt
lang: kt
loc: 53
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]"
---
## Purpose

Tests one `PacketInfoQueue` behavior: after `close()`, `tryAdd` rejects the packet and its buffer goes back to the pool.

## In the system

Tests `PacketInfoQueue("test", executor, { true })` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]). Swaps `BufferPool.returnBuffer` to collect returned arrays, restoring it after the spec.

## Behavior notes

1. `tryAdd` on a closed queue returns false and the packet's buffer is returned to the pool exactly once, verifiable as the collected array identity (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt:42-52).
2. Pool injection is via the mutable statics `BufferPool.returnBuffer`/`getBuffer` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt:29-37).
1. Structure (citation-gate pass, grep-verified): the file declares `PacketInfoQueueTest` (PacketInfoQueueTest.kt:23).

## Rust design

Port as `crates/bridge::util::packet_info_queue::tests`. In Rust the pool is a parameter, not a static: construct the queue with a counting pool handle and assert rejection + one buffer return. Add the un-closed happy path, which upstream leaves implicit.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::packet_info_queue::tests`. No fixtures.

## Open questions

none
