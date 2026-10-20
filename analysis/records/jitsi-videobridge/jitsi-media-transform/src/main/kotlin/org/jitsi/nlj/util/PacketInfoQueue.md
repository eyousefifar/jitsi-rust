---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt
lang: kt
loc: 47
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: adapt
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tokio, bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

The queue that hands packets from the I/O thread to the receiver's and sender's processing executor. It extends the jitsi-utils `PacketQueue` with one rule: the queue owns every packet passed to it, so a rejected packet's buffer still returns to the pool (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt:23-27).

## In the system

`RtpReceiverImpl` builds one for incoming packets with `handleIncomingPacket` as the handler and a configured capacity (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:107-112, config key at 165). `RtpSenderImpl` does the same with `handlePacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:104-109, config key at 384). This queue is the receive/send handoff point that R-mx-006 covers: ordered, per-endpoint, bounded.

## Behavior notes

1. Construction: `PacketQueue<PacketInfo>(capacity, null, id, handler, executor)` with capacity defaulting to 1024 (PacketInfoQueue.kt:28-33).
2. `releasePacket(pkt)` returns the packet's buffer to `BufferPool` (PacketInfoQueue.kt:34-36).
3. `tryAdd` returns whether the packet was accepted; when it was not (closed queue), the buffer is returned to the pool and the caller must not touch the packet again (PacketInfoQueue.kt:38-46).
4. The upstream test pins fact 3: a closed queue rejects `tryAdd` and the exact buffer appears in the pool-return collector (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt:41-49).
5. The base `PacketQueue` (jitsi-utils `org.jitsi.utils.queue.PacketQueue`) provides close, capacity, and handler dispatch; its source is outside `reference/` and its exact overflow/close semantics beyond fact 3 are `unverified`.

## Rust design

Adapt, not port. The Rust handoff is a bounded `tokio::sync::mpsc::channel<PacketInfo>` per endpoint, per R-mx-006 and docs/07-rust-port-architecture.md#4 ("one bounded mpsc channel per endpoint for ordered packet processing").

- Ownership rule of fact 3 comes free: moving a `PacketInfo` into `try_send` transfers ownership. On full or closed, the returned `PacketInfo` value is dropped, and its pool handle's `Drop` returns the buffer (see the BufferPool record). The upstream "callers must not use it afterwards" warning becomes unrepresentable.
- `releasePacket` disappears as a method; buffer recycling is the `Drop` of the buffer handle type.
- Keep the config keys and defaults observable: `jmt.transceiver.recv.queue-size` and `jmt.transceiver.send.queue-size` (RtpReceiverImpl.kt:165; RtpSenderImpl.kt:384), defaulting to 1024 where upstream does (fact 1). Channel bounds shape backpressure, so the values are behavior (docs/10#2 S3).
- The handler closure and executor threads fold into the endpoint task that owns the receive loop; no `ExecutorService` remains.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: the queue itself allocates no packet data; one channel node per send in `mpsc`, amortized by the channel's internal ring.
2. Copies: none; the `PacketInfo` handle moves.
3. Locks/channels: exactly one channel operation per packet on this seam — that is the S3 design, and it replaces upstream's queue-plus-executor handoff.
4. Syscalls: none (no wakeup when the consumer is already polled; tokio wakers only on empty/full transitions). `unverified`: wakeup costs must be profiled at M2; if they show, docs/10 S3 names `crossbeam`/`ringbuf` as alternatives.
5. At 10x scale: the bound (1024 by default) caps queue memory per endpoint; overflow becomes backpressure, never unbounded growth.
6. Technique: S3 directly (bounded channel handoff between I/O and processing).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bounded `tokio::mpsc` with move semantics and Drop-based buffer return | One predictable channel op per packet; rejected-packet leak class eliminated | medium | The bound both orders per-endpoint work and encodes backpressure (R-mx-006, docs/10#2 S3) |

## Tests and fixtures

Port `PacketInfoQueueTest.kt` (53 loc) as the closed-channel case: sending into a closed channel must drop the packet and return exactly that buffer to the pool collector (fact 4). Add a Rust case for the full-channel case (send fails, buffer returns, endpoint stays alive). No fixtures.

## Open questions

- Whether upstream's `PacketQueue` drops the oldest packet, the newest, or blocks when full is `unverified` (fact 5). Resolve by reading jitsi-utils `PacketQueue` before fixing the overflow policy; the Rust channel currently implies "reject newest, backpressure" semantics.
