---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt
lang: kt
loc: 155
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-007]
touchpoints: [RTP, transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
---

## Purpose

Maps a wrapped sequence number (RTP sequence, RTP timestamp, VP8/VP9 PictureID) to a monotonic 64-bit index, after RFC 3711 section 3.3.1 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:19-20, 90). Callers use the unwrapped indexes to key retransmission caches, rewrite histories, and feedback trackers.

## In the system

Pre-built trackers: `PictureIdIndexTracker` (15 bits), `RtpSequenceIndexTracker` (16 bits), `RtpTimestampIndexTracker` (32 bits) (IndexTracker.kt:23-30). Users of `RtpSequenceIndexTracker`: `ResumableStreamRewriter` history (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt:146-149), `RtpPacketCache` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:130), `ClassicTransportCcEngine.PacketDetailTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:314), `TransportFeedbackAdapter.seqNumUnwrapper` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt:390), and `Av1DDParser.indexTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:147). This is the shared primitive behind both rewriting (R-mx-007) and transport-cc (R-mx-003).

## Behavior notes

1. Base state: a rollover counter `roc` and `highestSeqNumReceived: T?` (IndexTracker.kt:72-75). The class is not thread-safe; callers synchronize. `unverified`: no explicit statement in the file, but no synchronization exists in it.
2. `IntIndexTracker(bits)` requires bits in 1..31; `LongIndexTracker(bits)` requires 1..63 (IndexTracker.kt:32-34, 52-54).
3. Wrap-aware signed delta: `diff = a - b`; if `diff < -(1 shl (bits-1))` add `1 shl bits`, if `diff > (1 shl (bits-1))` subtract it (IndexTracker.kt:42-49, 62-69). This is the RFC 1982-style serial comparison.
4. Derived predicates: `isOlderThan(a,b) = delta(a,b) < 0`; `rollsOver(a,b) = isOlderThan(a,b) && b < a`; `isNewerThan(a,b) = !isOlderThan(a,b) && a != b` (IndexTracker.kt:37-38, 82).
5. `isValid(t)` bounds the input to `[0, 1 shl bits)`; `validate` throws `IllegalArgumentException` outside it (IndexTracker.kt:40, 83-87). The test asserts this for `update`, `interpret`, and `resetAt` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt:32-46).
6. Index math: `addRollover(seqNum, roc) = (1 shl bits) * roc + seqNum` (IndexTracker.kt:36, 56).
7. `update(seqNum)` advances state: the first value ever returns itself as index and becomes the highest; a forward rollover increments `roc`; a value from the previous roc band yields `roc - 1`; `highestSeqNumReceived` advances when the input is newer (IndexTracker.kt:95, 107-141).
8. `interpret(seqNum)` computes the same index without changing `roc` or the highest; the doc warns that queries (NACKs, TCCs) must not desync the tracker (IndexTracker.kt:98-101). Callers rely on this: PacketCache.kt:159-164 and ClassicTransportCcEngine.kt:315-318 both `interpret` in comments naming NACKs/TCCs.
9. `resetAt(seq)` forces `seq` to be the new highest: when it is older than the current highest, `roc` increments first (IndexTracker.kt:143-152).
10. A first value interpreted without any prior `update` returns the raw number as index (IndexTracker.kt:108-114). `RtpPacketCache` treats negative results from that case as invalid and returns null (PacketCache.kt:162-164).

## Rust design

Port exactly, as pure logic. No async, no locks.

- `struct SeqIndexTracker { bits: u32, roc: i64, highest: Option<u64> }` with an internal `delta` implementing fact 3 on `i64`. One type covers the `Int` and `Long` variants: Kotlin needed two because of JVM boxing; Rust stores the raw value as `u64` and validates against `1 << bits`. Provide named constructors `rtp_sequence_tracker()` (16 bits), `picture_id_tracker()` (15 bits), and `rtp_timestamp_tracker()` (32 bits) mirroring IndexTracker.kt:23-30.
- Keep the three public methods `update`, `interpret`, `reset_at` with identical state semantics (facts 7 to 9). `interpret` must be side-effect free; enforce with `&self` while `update`/`reset_at` take `&mut self`. The borrow checker then guarantees the NACK-desync bug of fact 8 cannot happen silently.
- Replace the thrown `IllegalArgumentException` with `Result<i64, InvalidSeq>` or a debug-assert plus clamped error; production callers already treat out-of-range input as a programming error (fact 5).
- Keep negative-index outputs possible from `interpret` on a fresh tracker (fact 10); callers filter them (PacketCache.kt:164), so do not silently clamp.
- The comparison helpers of fact 4 become free functions `is_older_than(a, b, bits)`; `ResumableStreamRewriter.isNewerThan` ports against them (see the ResumableStreamRewriter record, fact 3).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per call: zero — the sealed class does arithmetic only; `highestSeqNumReceived` boxes `Int`/`Long` on the JVM (IndexTracker.kt:75), which the Rust `Option<u64>` removes.
2. Copies: none. 3. Locks: none inside; callers own synchronization. 4. Syscalls: none.
5. At 10x scale: constant memory (two fields). It runs per packet in up to five subsystems; arithmetic cost only. Nothing breaks first.
6. Technique: none of docs/10 sections 2 to 4 applies beyond removing the JVM boxing, listed below.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Unboxed `Option<u64>` state | Removes a heap box per tracked packet on JVM; in Rust it is free by construction | low | Fixed-shape state on the per-packet path belongs in registers (docs/10#2 S1 spirit) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/IndexTrackerTest.kt` (293 loc) wholesale: input validation (lines 32-46), first-number and rollover indexing (lines 48+), and the `interpret` non-mutating cases. Add a property test: for random walks, `update` indexes must be strictly monotonic except at `reset_at` boundaries. No fixtures.

## Open questions

- Resolved: `resetAt` has production callers in the jvb scalability maps (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt:62; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt:81). The Rust port must keep it.
