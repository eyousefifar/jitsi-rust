---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt
lang: kt
loc: 214
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
---

## Purpose

The per-frame rewrite table of the VP9 projection. One instance holds the projected SSRC, timestamp, sequence-number delta, picture ID, and TL0PICIDX for one accepted frame, plus the marker policy, and applies them to packets in place (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt:25-31, 121-157).

## In the system

Only `Vp9AdaptiveSourceProjectionContext` creates instances, in its four creation modes, and stores them on `Vp9Frame.projection`; it also creates one frame-less instance from the incoming `RtpState` as the seed `lastVp9FrameProjection` (Vp9AdaptiveSourceProjectionContext.kt:67-72, 349-359, 397-402, 441-446, 537-547). The context calls `accept` per packet and `close` on encoding switches (Vp9AdaptiveSourceProjectionContext.kt:136-137, 317). It is the VP9 analogue of the VP8 `VP8FrameProjection` record; that record is not re-derived here.

## Behavior notes

1. Fields are set at construction: diagnostic context, nullable projected frame, projected SSRC, projected timestamp, `sequenceNumberDelta`, projected picture ID, projected TL0PICIDX, `mark`, and the `created` instant used for encoding-switch timestamp math (Vp9FrameProjection.kt:47-86).
2. `closedSeq` starts at -1 (open). A closed projection admits only packets with a sequence number older than `closedSeq` (Vp9FrameProjection.kt:88-93, 174-180).
3. The secondary constructor builds the seed projection: no frame, picture ID 0, TL0PICIDX 0, `mark` false, `created` null; its projected sequence range is the raw delta (Vp9FrameProjection.kt:104-119, 183-197).
4. `rewriteRtp` writes, in place: SSRC, timestamp, rewritten sequence number, TL0PICIDX (only when the packet carries one), and picture ID; when `mark` is set and the packet is end-of-frame, it sets the marker bit — it never clears an existing marker (Vp9FrameProjection.kt:148-157).
5. A trace time-series point (`rtp_vp9_rewrite`) with original and projected fields is emitted only when trace logging is enabled (Vp9FrameProjection.kt:130-146).
6. `accept` first requires the packet to match this projection's frame (`Vp9Frame.matchesFrame`), then checks the closed bound under a lock on the frame (Vp9FrameProjection.kt:169-181).
7. `earliestProjectedSeqNum`/`latestProjectedSeqNum` apply the delta to the frame's current known sequence range, re-reading it under the frame lock (Vp9FrameProjection.kt:183-197).
8. `close()` freezes `closedSeq` at the frame's latest known sequence number, so late packets of the old encoding cannot overlap the new projection (Vp9FrameProjection.kt:202-206).

## Rust design

`struct Vp9FrameProjection` — plain data plus two methods, no trait needed. `closed_seq: Option<u16>` replaces the -1 sentinel. The projected frame becomes `frame: Option<NonNull>`-free ownership: in the Rust port the frame lives in the picture map and the projection stores the projected scalars only; `accept` takes `&Vp9Frame` as a parameter instead of holding a back-reference, which removes upstream's frame back-pointer and its `synchronized(frame)` blocks entirely (single-owner access, R-mx-006). `rewrite_rtp(&self, pkt: &mut Vp9Packet)` keeps the in-place writes of fact 4 exactly (docs/10 S4: zero-copy header rewriting). The trace point becomes a `tracing` event behind a feature/level check, so field formatting never runs when disabled.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet — one delta application and up to five in-place header writes; zero allocations; zero copies of payload; one lock acquire per accept/close upstream, removed by ownership in the port; no syscalls. At 10x scale nothing grows: one projection per accepted frame, frames bounded by the 500-picture map.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the frame back-pointer; pass `&Vp9Frame` to `accept`/`close` | Removes per-packet lock acquire and the shared-mutable back-reference | low | The context already owns both objects on one task (R-mx-006); the synchronization defends against nothing (docs/10#2 S3) |

## Tests and fixtures

No dedicated upstream test; behavior is pinned by `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt` (marker policy, closed projections, continuity across switches). That is the written reason for the single indirect `tests_to_port` entry (docs/11 section 3.1 rule 2). No dedicated fixture; the context record's `rtp/` VP9 captures cover it.

## Open questions

none
