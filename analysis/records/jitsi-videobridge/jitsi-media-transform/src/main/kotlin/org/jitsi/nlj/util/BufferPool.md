---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt
lang: kt
loc: 29
kind: source
subsystem: media.util
priority: 0
target: bridge
status: done
decision: replace
risk: medium
requirements: [R-ar-003, R-mx-006]
touchpoints: [RTP, SRTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
---

## Purpose

Global indirection for packet buffer acquisition and release. The comment states the contract: all byte buffers the pipeline needs come from `getBuffer`; every used buffer goes back through `returnBuffer` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt:19-23). By default it allocates fresh arrays and frees nothing; the bridge installs a real pool at startup.

## In the system

The `jvb` binary wires it to the global `ByteBufferPool` in `setupBufferPools()` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:261-264), together with the `rtp` module's equivalent pool (Main.kt:261-262) and ice4j (Main.kt:265-269). The same function sets the packet headroom constants `BYTES_TO_LEAVE_AT_START_OF_PACKET`/`..._OF_PACKET` (Main.kt:267-270), which docs/10 section 2 S1 calls out as pool rules to mirror. Consumers on the media path: `PaddingVideoPacket` acquires (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt:39), `DtlsStack` acquires and returns (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsStack.kt:230, 257, 261), and returns happen in `RtpReceiverImpl` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:283, 299), `RtpSenderImpl` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:259, 319), `Node` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:285), `AudioRedHandler` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:198), `RtcpTermination` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:123), `NackHandler` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt:78), `PacketInfoQueue` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt:35), and `PacketCache` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:132-134). Tests swap the function vars to observe returns (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt:30-35).

## Behavior notes

1. The object holds two mutable static functions: `getBuffer: (Int) -> ByteArray` defaulting to `ByteArray(size)`, and `returnBuffer: (ByteArray) -> Unit` defaulting to a no-op (BufferPool.kt:24-28).
2. The library never pools by itself; without installation by the host binary, every acquire allocates and every return leaks to the GC (BufferPool.kt:26-27).
3. Installation is a startup step of the `jvb` binary: both functions are pointed at the shared `ByteBufferPool` (Main.kt:263-264).
4. `returnBuffer` receives the raw backing array; ownership of the array, not of any wrapper object, is what cycles through the pool (PacketInfoQueue.kt:35; NackHandler.kt:78).
5. Upstream overrides the vars in unit tests to track buffer lifecycle instead of pooling (PacketInfoQueueTest.kt:30-35; jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt:51-52).

## Rust design

Replace, do not port. Reason: the file is a pair of globally mutable function pointers — a pattern that needs `unsafe static mut` in Rust and defeats the borrow checker's ownership checking exactly where R-ar-003 demands pool discipline. The Rust design achieves the same lifecycle with safer machinery:

- Packet payloads live in `bytes::BytesMut` handles allocated from a bounded pool owned by the transport layer (docs/10-performance-playbook.md#2 S1; R-ar-003 "buffers pass as pooled handles").
- Release is automatic: a handle type whose `Drop` returns the buffer to its pool. Every upstream `returnBuffer` call site (In the system) becomes a plain drop or end of scope. Double-return becomes impossible by construction; upstream instead relies on call-site discipline (facts 4 and 5).
- The pool preserves upstream's headroom rule: reserve space at the buffer start for headers rewritten in place (Main.kt:267-270; docs/02 `RtpPacket.BYTES_TO_LEAVE_AT_START_OF_PACKET` as cited in docs/10 S1).
- Tests that today swap the statics get an injectable `Pool` trait instead (fact 5), keeping the observability of return behavior without global state.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: with the default no-op install, one `ByteArray` per packet plus growth copies (fact 2). With the pool installed, amortized zero. The Rust design makes zero the guaranteed steady state (R-ar-003).
2. Copies: pool handles avoid the copy; headroom at the start of the buffer avoids reallocation on header rewrite (Main.kt:267-270).
3. Locks: upstream pool implementations are `unverified` (they live in jitsi-utils/jvb `ByteBufferPool`, outside this file). The Rust pool should be thread-local or sharded; decide by benchmark at M2 (docs/10#2 S1).
4. Syscalls: none; pooling removes allocator pressure, not syscalls.
5. At 10x scale: an unbounded pool is the risk. Bound the pool and drop excess buffers; GC no longer hides over-retention.
6. Technique: S1 directly — this file is the S1 seam for the whole pipeline.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `BytesMut` handles with `Drop`-based pool return | Removes per-packet allocation and makes double-return unrepresentable | medium | Ownership in the type system replaces global function-pointer discipline (docs/10#2 S1, R-ar-003) |

## Tests and fixtures

No dedicated upstream unit test exists for this file; there is nothing to port for the class itself. Port `PacketInfoQueueTest.kt` (exercises the return path through an injected observer, PacketInfoQueueTest.kt:30-35) and the buffer lifecycle checks inside `EndToEndHarness.kt` (51-52). Acceptance for the pool itself is the M2 transport benchmark gate (docs/10 section 6) plus a leak test: sustained packet echo must hold a stable pool size.

## Open questions

- The jitsi-utils/jvb `ByteBufferPool` implementation (sizing classes, ceiling) is outside `reference/` and `unverified`. Resolve by reading the `org.jitsi.videobridge.util.ByteBufferPool` import target (Main.kt:44) when scoping pool parameters, or by benchmarking pool sizes directly at M2.
