---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java
lang: java
loc: 171
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: replace
risk: medium
requirements: [R-ar-003, R-mx-006]
touchpoints: [RTP, SRTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/SrtpUtils.kt]]"
---

## Purpose

Mutable (buffer, offset, length) view over a byte array. It is the storage base of every packet type: `Packet` extends it (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:22-26), and RTP, RTCP, and unparsed packets all inherit from `Packet`. The public fields let hot-path code read `buffer.buffer`, `buffer.offset`, `buffer.length` with no accessor cost (ByteArrayBufferImpl.java:29-33).

## In the system

`Packet` is the only subclass in the tree (grep for `ByteArrayBufferImpl` finds Packet.kt and this file only). The `org.jitsi.utils.ByteArrayBuffer` interface it implements lives in the external jitsi-utils dependency; it is `unverified` in `reference/`. Consumers reach the three fields directly: the DTLS demux at the endpoint reads them (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:472), and `toHex` on the interface reads them (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/ByteArrayBuffer.kt:23). Growth goes through the rtp module's `BufferPool` function vars, which the `jvb` binary points at the global `ByteBufferPool` at startup (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:261-262; see [jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.md] for the twin seam).

## Behavior notes

1. State is three public mutable fields: `buffer`, `offset`, `length` (ByteArrayBufferImpl.java:29-33). FindBugs `PA_PUBLIC_PRIMITIVE_ATTRIBUTE` is suppressed on purpose (ByteArrayBufferImpl.java:24).
2. The no-argument constructor uses a zero-length array (ByteArrayBufferImpl.java:42-47).
3. `setOffset`, `setLength`, `setOffsetLength` write without any bounds check; each carries a `TODO check bounds?` comment (ByteArrayBufferImpl.java:59-81).
4. `readRegionToBuff` silently returns without copying when `off < 0`, `len <= 0`, the read would run past the array, or the out buffer is too small (ByteArrayBufferImpl.java:83-93). Errors are invisible.
5. `append` grows then copies `len` bytes at `length + offset` (ByteArrayBufferImpl.java:102-113).
6. `grow` reallocates through `BufferPool.getGetArray()`, copies the current segment to offset 0, resets `offset = 0`, and returns the old array to `BufferPool.getReturnArray()` (ByteArrayBufferImpl.java:126-141).
7. `shrink` only reduces `length`, clamped at 0; the bytes stay in the array (ByteArrayBufferImpl.java:148-156).
8. `isInvalid()` is a constant `false` (ByteArrayBufferImpl.java:166-170).
9. Dead surface, verified by grep over the whole clone at analysis time: `append`, `grow`, `shrink`, and `readRegionToBuff` have no callers in `reference/jitsi-videobridge`. Packets in this code base are fixed-size views; nothing resizes them on the media path.
10. The clone-with-headroom semantics that actually matter live one level up, in `Packet.cloneBuffer` (Packet.kt:51-60), not here.

## Rust design

Replace, do not port. Reason: the class exists to give Java a slice type. Rust already has one. A packet holds a pooled `bytes::BytesMut` handle plus `offset: usize, len: usize` (R-ar-003); header and payload reads are slice indexing, and the public-field reads become plain field or slice access.

- Drop the mutation API entirely (`append`/`grow`/`shrink`/`readRegionToBuff`). Fact 9 shows nothing calls it, so removing it changes no observable behavior. Resizing needs in the Rust port (for example appending an SRTP auth tag) are covered by the headroom rule in [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]: `BYTES_TO_LEAVE_AT_END_OF_PACKET = 20` reserves the space up front.
- Drop the unchecked setters. The port keeps offset/length valid by construction: they change only through parsing functions that take the whole buffer.
- Pool discipline comes from the transport-owned pool with `Drop`-based return, per [jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.md]. `grow`'s pool cycle (fact 6) becomes dropping the old handle.
- Error handling: the silent no-ops of fact 4 become typed errors or panics in debug builds. Silent truncation hides wire corruption.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero on the read path (this is a view, ByteArrayBufferImpl.java:29-40). The Rust design keeps this: a slice over a pooled buffer allocates nothing.
2. Copies: zero for reads; `grow` copies the whole segment when it fires (fact 6). With growth removed (fact 9), zero.
3. Locks: none. One packet is owned by one endpoint task (R-mx-006).
4. Syscalls: none.
5. At 10x scale: nothing here breaks. The risk is pool exhaustion upstream of this view, handled at the pool seam.
6. Technique: S1 and S4 from docs/10 section 2 apply through the pooled-handle design; the file itself adds no technique.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pooled `BytesMut` handle plus explicit offset/len instead of a self-referential growable buffer | Removes the grow-copy path and keeps per-packet allocation at zero | low | Checklist items 1-2: a slice never reallocates; growth is dead code anyway (fact 9, docs/10#2 S1) |
| Delete the unchecked-setter surface | Compile-time guarantee that offset/length stay in range | low | Checklist item 5: a stale length is the classic corrupt-forward bug; Rust bounds checks catch it |

## Tests and fixtures

No dedicated upstream test exists for this class; `tests_to_port` is empty. Its behavior survives through the clone semantics of [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt] and the pool lifecycle tests named there. Acceptance: the module's packet tests pass with the slice design, and a pool-stability test holds buffer count flat under sustained echo.

## Open questions

- The `org.jitsi.utils.ByteArrayBuffer` interface contract (jitsi-utils) is outside `reference/` and `unverified`. Resolve only if a ported consumer relies on interface-level dispatch; the vendored tree uses concrete types.
