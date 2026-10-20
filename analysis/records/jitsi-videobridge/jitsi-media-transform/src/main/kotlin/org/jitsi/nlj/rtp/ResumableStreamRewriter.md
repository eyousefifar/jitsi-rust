---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt
lang: kt
loc: 259
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
---

## Purpose

Rewrites RTP sequence numbers of one SSRC so the receiver never sees gaps the bridge created by dropping packets. Accepts or drops are declared by the caller. An optional bounded history keeps the accept/drop map, so a retransmission or a late packet still gets the number the receiver expects.

## In the system

docs/02-media-plane.md#4.4 names this class: it keeps the receiver-visible stream continuous across discards and encoding switches (docs/02-media-plane.md:134-141). Sequence-number continuity is one half of the `doc/svc.md` projection rules (docs/02-media-plane.md:140).

The only main-tree user is `DiscardableDiscarder`. It holds one rewriter per SSRC in a synchronized LRU map capped at 1024 SSRCs and calls `rewriteRtp(accept, packet)` per packet, then drops the packet if the caller discarded it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt:33-39).

`RtpReceiverImpl` builds two discarders: the audio-path `silenceDiscarder` with `keepHistory=false` and the video-path `paddingOnlyDiscarder` with `keepHistory=true` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:126-127). In the receive pipeline they run after `PaddingTermination` (RtpReceiverImpl.kt:234, 240) and before the video parser (RtpReceiverImpl.kt:248-258). Each pipeline runs on the endpoint's ordered queue, which is why the unsynchronized rewriter is safe (docs/02-media-plane.md:226-229).

docs/07-rust-port-architecture.md#3.3 lists this file as pure logic: port faithfully with golden tests.

## Behavior notes

1. State: `seqnumDelta` (accepted-minus-received delta, mod 2^16), `highestSequenceNumberSent` (-1 means none yet), and an optional `history`. The class is not thread-safe; callers must synchronize (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt:24-49).
2. `rewriteRtp` computes the new number and writes it back into the packet in place, and only when it differs. The payload is never copied (ResumableStreamRewriter.kt:56-62).
3. No-history path. On accept: `new = (seq - delta) & 0xffff`; raise `highestSequenceNumberSent` when newer. On drop: raise `delta` to `(seq - highest) & 0xffff` when newer, and return the original number (ResumableStreamRewriter.kt:82-103). `isNewerThan` is the RFC-1982-style serial comparison from IndexTracker.kt:82.
4. History is lazy. It is created on the first drop when `keepHistory=true`, seeded with the current highest number as an accepted packet (ResumableStreamRewriter.kt:73-76, 240-244). The upstream comment notes many streams never discard, so history often stays null (ResumableStreamRewriter.kt:74).
5. Once history exists, all rewriting delegates to it and the plain delta state freezes (ResumableStreamRewriter.kt:78-80).
6. History holds at most `MAX_REWRITE_HISTORY = 1000` entries. Upstream marks the value "uninformed"; it should cover about one RTT of retransmissions (ResumableStreamRewriter.kt:246-253).
7. History maps each received seq to a monotonic 64-bit index via `RtpSequenceIndexTracker`, then computes a new index in the rewritten space (ResumableStreamRewriter.kt:146-149; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:27).
8. New forward packet: `newIndex = newestNewIndex + (indexGap - (1 if dropped else 0))`. Intermediate indices are back-filled with unknown-accept entries so a late arrival in the gap can claim its slot (ResumableStreamRewriter.kt:161-180).
9. Retransmission of an in-history slot: fill the slot's accept decision. A first drop there increments `gapsLeft` (ResumableStreamRewriter.kt:182-197). `gapsLeft` is a statistics counter only (ResumableStreamRewriter.kt:106-107; asserted in ResumableStreamRewriterTest.kt:245-255).
10. A packet older than `firstIndex` but inside the window extends the map backwards, back-fills the span, and moves `firstIndex` (ResumableStreamRewriter.kt:199-220).
11. A packet older than the whole window gets a best-effort projected number from the oldest known delta (ResumableStreamRewriter.kt:222-231).
12. A dropped packet returns its original number, so `rewriteRtp` writes nothing for it (ResumableStreamRewriter.kt:235-237).

## Rust design

`ResumableStreamRewriter` stays a plain synchronous struct. No async, no I/O.

- `struct ResumableStreamRewriter { delta: u16, highest_sent: Option<u16>, history: Option<RewriteHistory>, keep_history: bool }`. Replace the Kotlin `-1` sentinel with `Option<u16>`. Keep the `isNewerThan` serial-number comparison as a helper on `u16` (port IndexTracker.kt:82 exactly).
- `fn rewrite_rtp(&mut self, accept: bool, packet: &mut RtpPacket)` writes the sequence number field in place only when it changes, matching fact 2 and the zero-copy rule (docs/10-performance-playbook.md#2, S4).
- `RewriteHistory` is a fixed array of 1000 entries, allocated only on first drop: `[Entry; 1000]` with `Entry { accept: Option<bool>, new_index: i64 }`. This mirrors upstream's pre-filled `ArrayCache` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:40) but holds items by value, so history operation becomes allocation-free after construction. Port `IndexTracker` (16-bit seq to monotonic index) as its own module; this record does not re-derive it.
- Ownership: one rewriter per SSRC lives inside the receive-pipeline node owned by the endpoint task. The endpoint task is the only accessor, so no lock is needed (R-mx-006). Replace the synchronized LRU map of DiscardableDiscarder.kt:33-34 with a plain hash map plus explicit eviction under the same 1024-SSRC cap.
- Errors: upstream throws `IllegalStateException` on an inconsistent cache (ResumableStreamRewriter.kt:167, 186, 205, 227). The port makes those states unreachable by construction or returns a typed error; it must never silently mis-number.
- Change from upstream that is safe: entries by value instead of boxed `RewriteHistoryItem`. It changes no observable behavior. Everything else is a faithful port, per docs/07-rust-port-architecture.md#3.3.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero on the no-history path (pure arithmetic, ResumableStreamRewriter.kt:82-103). The history path allocates one item per insert (ResumableStreamRewriter.kt:141, 154, 177, 215). Count can be zero with a fixed array.
2. Copies: none. The sequence number is edited in place inside the packet buffer (ResumableStreamRewriter.kt:59-61).
3. Locks per item: none inside the class. The caller's synchronized per-SSRC map costs a lock per packet (DiscardableDiscarder.kt:33-38); move it off the hot path.
4. Syscalls: none.
5. At 10x scale: memory is bounded (1024 SSRCs times 1000 entries of ~24 bytes, only for discarding streams). Lookup is O(1). Nothing breaks first.
6. Applied techniques: S1 (buffer/pool discipline via fixed history) and S3 (lock-free ownership) below. Others do not apply: no I/O, no crypto, no timers here.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed-array history with items by value (no heap per insert) | Removes per-insert allocation on the video discard path (padding drops are common) | low | Entries are fixed shape; heap churn per packet is pure waste (docs/10#2 S1) |
| Per-endpoint ownership of the SSRC map, no synchronized map | Removes one lock acquire per forwarded packet | low | Ordered per-endpoint processing (R-mx-006) already serializes access; the lock defends against nothing (docs/10#2 S3) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ResumableStreamRewriterTest.kt` wholesale. It covers: the no-history trace with retransmissions and wraparound (lines 26-123), the history in-order trace (lines 125-193), and the reordering trace with `gapsLeft`, gap fills, and pre-wraparound ages (lines 195-274). This is a pure-logic test, so no wire fixture is required for acceptance (`fixtures_needed` is empty). A later integration fixture can replay a padded video stream through the receive pipeline, but the unit test is the gate.

## Open questions

- docs/02-media-plane.md:139 describes the rewriter handing RTP state between codec contexts on encoding switches. In the current tree only `DiscardableDiscarder` uses this class. A second pass over `reference/jitsi-videobridge` git history (or `libjitsi`) would confirm whether the projection contexts reuse it or carry their own state; this record assumes discarder-only scope. Resolve by grepping the projection/codec-context records once they exist.
