---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt
lang: kt
loc: 32
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: replace
risk: medium
requirements: [R-ar-003, R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---

## Purpose

The `rtp` library's global indirection for packet buffer acquisition and release. The class comment states the contract: every `ByteArray` the library needs for packets comes from `getArray`, and a finished buffer goes back through `returnArray` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt:19-25). Defaults allocate fresh and free nothing; the host binary installs a real pool at startup.

## In the system

The `jvb` binary wires both function vars to the global `ByteBufferPool` in `setupBufferPools()`, next to the parallel `org.jitsi.nlj.util.BufferPool` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:260-264; paired record [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]). Library users on the wire path: `Packet.cloneBuffer` acquires with end headroom so an SRTCP auth tag fits without reallocation (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:51-67); `RtpPacket` create/rewrite paths acquire and return (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:358, 392); `ByteBuffer.clone` and `plus` acquire (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteBuffer.kt:32, 205); RTCP builders acquire fixed-size arrays for outgoing PLI/FIR/SR/RR (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt:217, RtcpRrPacket.kt:85, rtcpfb/payload_specific_fb/RtcpFbFirPacket.kt:104, RtcpFbPliPacket.kt:60). `ByteArrayBufferImpl` wraps these arrays as packet views (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java).

## Behavior notes

1. The companion object holds two mutable static function vars: `getArray: (Int) -> ByteArray` defaults to `ByteArray(size)`, and `returnArray: (ByteArray) -> Unit` defaults to a no-op (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt:27-31).
2. The library never pools by itself. Without the host install, every acquire allocates and every return leaks to the garbage collector (fact 1).
3. Installation is a startup step: `setupBufferPools()` points both vars at `ByteBufferPool.getBuffer`/`returnBuffer` (Main.kt:261-262). The same function wires the `nlj` pool (Main.kt:263-264).
4. `returnArray` receives the raw backing array. Ownership of the array, not of any wrapper object, is what cycles (RtpPacket.kt:392 passes `oldBuffer`).
5. Acquisition sizes are call-site determined; there is no sizing-class or ceiling logic in this file. The upstream pool implementation behind `ByteBufferPool` lives outside `reference/` and stays `unverified`.

## Rust design

Replace, do not port. Reason: the file is a pair of globally mutable function variables, a pattern that needs `unsafe static mut` in Rust and hides buffer ownership exactly where R-ar-003 demands pool discipline. The Rust design reaches the same lifecycle with safer machinery, shared with the paired `nlj` pool record:

- Packet payloads live in `bytes::BytesMut` handles acquired from one bounded pool owned by the transport layer (docs/10-performance-playbook.md#2 S1; R-ar-003).
- Release happens through `Drop` on the handle, so every upstream `returnArray` call site becomes a scope end. Double-return is unrepresentable; upstream relies on call-site discipline (facts 4 and 2).
- The pool preserves upstream's headroom rules: space at the end for the SRTCP auth tag (Packet.kt:62-67) and the start-of-packet reserve wired in Main.kt (docs/10 S1).
- Tests that today swap the statics get an injectable `Pool` trait instead, keeping observability without global state.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: with defaults, one `ByteArray` per acquire (fact 2). With the pool installed, amortized zero. The Rust design makes zero the steady state (R-ar-003).
2. Copies: none in this file; the pool removes allocator pressure around the copies its users make.
3. Locks: none in this file; the upstream pool implementation is `unverified` (fact 5). Shard or thread-localize the Rust pool, decided by benchmark at M2 (docs/10#2 S1).
4. Syscalls: none.
5. At 10x scale: an unbounded pool is the risk; bound it and drop excess buffers.
6. Technique: S1 directly. This file is one of the two S1 seams for the media pipeline.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pooled `BytesMut` handles with `Drop`-based return, shared design with the `nlj` pool record | Removes per-packet allocation; makes double-return unrepresentable | medium | Buffer ownership belongs in the type system (R-ar-003, docs/10#2 S1); two upstream pools collapse into one Rust pool |

## Tests and fixtures

No dedicated upstream unit test exists for this file, so `tests_to_port` is empty. Acceptance is behavioral: the ported `PacketInfoQueueTest.kt` and `EndToEndHarness.kt` buffer-lifecycle checks from the paired `nlj` record exercise the same pool through injected observers, and the M2 transport gate (docs/10 section 6) plus a leak test (sustained echo holds a stable pool size) close the record.

## Open questions

- The `ByteBufferPool` implementation behind Main.kt:261 (sizing classes, ceiling, thread discipline) lives outside `reference/` and is `unverified`. Resolve by reading the `org.jitsi.videobridge.util.ByteBufferPool` source or by benchmarking pool parameters at M2.
