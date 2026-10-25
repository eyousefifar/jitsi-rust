---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java
lang: java
loc: 731
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-006, R-mx-007]
touchpoints: [RTP, RTCP]
rust_crates: [bytes, tracing]
perf_items: 3
tests_to_port: ["jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
---
## Purpose

The VP8 projection context: a simulcast/temporal-scalability rewriter in the RFC 7667 sense. It groups packets into frames per SSRC, decides per frame (and per packet) what to forward at the current target index, and computes per-frame projections that rewrite SSRC, sequence number, timestamp, picture ID, and TL0PICIDX so every layer switch is invisible to the receiver (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java:34-41). It implements the VP8 rows of docs/02-media-plane.md#4.4 and doc/svc.md (R-mx-007).

## In the system

`AdaptiveSourceProjection.getContext` constructs it the first time a `Vp8Packet` carries both a temporal-layer index and a picture ID, and again on every layer-mode switch, always seeding from the previous context's `RtpState` (AdaptiveSourceProjection.java:262-275). `PacketHandler.transformRtp` calls its `rewriteRtp` and catches `RewriteException` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:73-96). It composes four collaborators: `VP8FrameMap` (per-SSRC frame history), `VP8Frame` (the frame record), `VP8QualityFilter` (which encoding/temporal layer to forward), and `VP8FrameProjection` (the per-frame rewrite table and in-place packet writer, VP8AdaptiveSourceProjectionContext.java:49-68). Wraparound-safe RTP math comes from `RtpUtils` and extended picture-ID/TL0PICIDX math from `VpxUtils` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt:54-109; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt:40-88).

## Behavior notes

1. State: one `VP8FrameMap` per incoming SSRC (`vp8FrameMaps` HashMap), one shared `VP8QualityFilter`, and `lastVP8FrameProjection` — the accepted projection with the highest sequence number, seeded from the incoming `RtpState` as an empty projection (VP8AdaptiveSourceProjectionContext.java:49-68, 75-87).
2. `accept` is `synchronized`. It rejects non-VP8 packets with a warning, inserts the packet into its SSRC's frame map, and drops packets of frames too old for the map (result null) (VP8AdaptiveSourceProjectionContext.java:260-279).
3. For a new frame: if it is a keyframe of an SSRC not currently projected, and the next TL0 frame of that SSRC was already decided against, the keyframe is downgraded to false — the bridge cannot enable an encoding starting from this frame (VP8AdaptiveSourceProjectionContext.java:283-297).
4. The frame decision runs `VP8QualityFilter.acceptFrame(frame, incomingEncoding, targetIndex, receivedTime)` and then `checkDecodability`; only then is `accepted` latched. If projection creation throws, `accepted` is reset to false so no accepted frame lacks a projection (VP8AdaptiveSourceProjectionContext.java:299-325).
5. `checkDecodability`: TL0, unknown-TL, and keyframes pass. Other frames walk backwards over consecutive picture IDs (gaps -> assume decodable); a frame is decodable iff the nearest earlier keyframe-or-lower-or-equal-layer frame was accepted (temporal nesting assumption). Running off the history start -> assume decodable (VP8AdaptiveSourceProjectionContext.java:343-378).
6. A new highest-sequence projection replaces `lastVP8FrameProjection` (VP8AdaptiveSourceProjectionContext.java:327-331). Per packet, acceptance is `frame.isAccepted() && frame.getProjection().accept(vp8Packet)` — the projection also rejects packets outside its frame or after its close (VP8AdaptiveSourceProjectionContext.java:335; VP8FrameProjection.java:185-208).
7. Projection creation has three modes (VP8AdaptiveSourceProjectionContext.java:383-401):
   a. Layer switch (projecting a new SSRC): asserts keyframe and start-of-frame; the projected sequence starts at last+1, plus one extra gap if the previous projected frame never saw its end (and the previous projection is closed so the gap stays); the timestamp advances `3000 * max(1, elapsed-33ms-units)`; picture ID and TL0PICIDX continue from the last projection (+1 each) or start from the frame when there is no last (VP8AdaptiveSourceProjectionContext.java:406-471).
   b. Reset (large gap flagged by the frame map): the last projection's deltas (seq, timestamp, picture ID, TL0PICIDX versus its own frame) are applied linearly to the new frame (VP8AdaptiveSourceProjectionContext.java:476-504).
   c. In-layer: walk accepted neighbor frames in the map accumulating `seqGap` and `picGap` from the reference frame to this frame, then apply the accumulated gaps to the reference projection's edge sequence number and fields; reference is the previous accepted frame, else the next accepted frame, else `lastVP8FrameProjection`'s own frame (VP8AdaptiveSourceProjectionContext.java:510-603).
8. Gap arithmetic collapses dropped frames: `seqGap` returns 0 when both frames are unaccepted with consecutive picture IDs; otherwise it subtracts one for an unaccepted frame whose end (or start) was never seen, and one more for any unaccepted earlier frame. `picGap` subtracts one when the earlier frame is unaccepted (VP8AdaptiveSourceProjectionContext.java:193-244). This leaves sequence gaps for lost packets in SVC mode, per docs/02-media-plane.md#4.4 row 5.
9. In-layer walks throw `IllegalStateException` when the map navigation contradicts the ordering assumption (VP8AdaptiveSourceProjectionContext.java:528-533, 545-550).
10. `needsKeyframe` is true when the quality filter wants one or when nothing has ever been projected (VP8AdaptiveSourceProjectionContext.java:605-619).
11. `rewriteRtcp` drops SRs whose sender SSRC is not the currently projected frame's SSRC; otherwise it rewrites the SR sender SSRC to the target SSRC and shifts the SR RTP timestamp by the last projection's timestamp delta (VP8AdaptiveSourceProjectionContext.java:628-653).
12. `getRtpState` returns the last projection's SSRC, latest projected sequence, and timestamp (VP8AdaptiveSourceProjectionContext.java:655-662).
13. `rewriteRtp` looks the frame up again by picture ID and throws `RewriteException` for: non-VP8 packet, missing picture ID, frame aged off the map since `accept`, or frame without a projection. Otherwise it delegates to the frame's projection, which edits SSRC/timestamp/seq/TL0PICIDX/pictureId in place (VP8AdaptiveSourceProjectionContext.java:671-705; VP8FrameProjection.java:147-175).
14. `getDebugState` reports per-SSRC frame-map sizes and the quality filter's debug state (VP8AdaptiveSourceProjectionContext.java:710-730).

## Rust design

`struct Vp8Context` implementing `ProjectionContext`, owned by `SourceProjection` in the endpoint task. Fields: `frame_maps: HashMap<u32, Vp8FrameMap>` (at most one entry per simulcast encoding), `quality_filter: Vp8QualityFilter`, `last_projection: Vp8FrameProjection`. Drop `synchronized`; single-owner access is guaranteed by R-mx-006.

- Keep the three creation modes as separate functions with the exact arithmetic of facts 7-8. All wraparound math goes through the ported `RtpUtils` and `VpxUtils` modules; do not reimplement inline.
- Facts 9's `IllegalStateException` and fact 13's `RewriteException` map to typed errors (`MapWalkInconsistent`, plus `RewriteError`). A map-walk inconsistency is a bug indicator: log at error level, and treat the packet as dropped, never panic the endpoint task.
- Assertions in `createLayerSwitchProjection` (keyframe, start-of-frame) become `debug_assert!` plus a graceful false path in release: upstream assertions can fire on malformed input, and a bridge must keep forwarding other streams.
- `receivedTime` comes from the packet's arrival timestamp already tracked by the receive pipeline; keep it `Option<Instant>` to match the null case in fact 7a.
- The `HashMap<Long, VP8FrameMap>` stays, but with at most three entries it can be a `smallvec` scanned linearly once profiles show the hash costs anything (see perf table).

Faithful-port scope per docs/07-rust-port-architecture.md#3.3 ("AdaptiveSourceProjection + rewriters ... port faithfully with golden tests"): every fact above is observable on the wire through the rewritten seq/timestamp/picture-ID streams.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet in steady state — one HashMap get (frame map by SSRC), one ring-cache lookup by picture ID, and one projection `accept` with comparisons; zero heap allocations on the accept path of an existing frame; a `VP8Frame` plus a `VP8FrameProjection` allocation per new frame; no data copies (rewrites are in place per fact 13); one monitor acquire per packet from `synchronized accept` and one from the frame map; no syscalls; at 10x scale the maps are bounded (500 frames per SSRC, VP8FrameMap.java:36) so memory is flat.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Remove `synchronized` methods; endpoint task owns the context | Two lock acquires per packet removed (context + frame map) | low | The accept path is already ordered per endpoint (R-mx-006); locks defend against nothing (docs/10#2 S3) |
| Replace the SSRC->frame-map `HashMap` with a 3-slot linear scan (one entry per simulcast encoding) | Removes one hash per packet; branch-predictable | low | Simulcast has at most ~3 encodings per source; a hash table is unearned generality (docs/10#5 item 1) |
| Allocate `Vp8Frame`/`Vp8FrameProjection` from a per-context pool (slab) instead of the heap | Removes two allocations per frame; steady-state zero alloc | medium | Fixed-shape, fixed-lifetime records; pooling must respect the 500-frame retention or correctness breaks (docs/10#2 S1) |

## Tests and fixtures

Port `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java` wholesale (1208 lines; ~20 tests plus a packet generator at 983-1208). It covers simulcast switching, temporal-layer filtering, non-scalable fallback, keyframe gating, and projection continuity — the golden oracle for facts 3-8 and 13. Required fixtures under `rtp/`: multi-SSRC VP8 simulcast captures with temporal layers, picture IDs, and TL0PICIDX, plus captures with reordering to exercise fact 8's unseen start/end adjustments. Risk is high, so the fixture set is the review gate (docs/11 section 3.1 rule 4).

## Open questions

1. Fact 7a's timestamp formula (`3000 * elapsed/33ms`, with `dividedBy(33).toMillis()` on a Duration) truncates in a specific way; the Rust port must match the truncation exactly. resolved: the truncation reduces to plain integer division — `Duration.dividedBy(33).toMillis()` is `floor(floor(elapsed_ns/33)/1e6)`, which by the nested-floor-division identity equals `floor(elapsed_ms/33)`, so the pure Rust function `(elapsed.as_millis() / 33).max(1) * 3000` (with the no-projection case fixed at 3000) reproduces it exactly; the formula sits at jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java:435-444 and the upstream test's expected timestamps already pin it.
2. Whether `result.isReset()` (fact 7b) can fire while the previous projection belongs to a different SSRC. The upstream code extrapolates from `lastVP8FrameProjection`'s frame regardless. resolved: yes, it can — reset detection runs inside the per-SSRC frame map (`vp8FrameMaps.get(vp8Packet.getSsrc())`, VP8AdaptiveSourceProjectionContext.java:91-95; `isLargeJump` compares against that map's own latest frame, VP8FrameMap.java:82-115) while `lastVP8FrameProjection` is a single context-wide field (VP8AdaptiveSourceProjectionContext.java:64-68), so a packet whose SSRC changed (encoder restart under the same encoding) hits a fresh map whose reset fires against a projection of the old SSRC; the port must detect the SSRC mismatch and reseed rather than extrapolate. See analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.md (corpus complete).
