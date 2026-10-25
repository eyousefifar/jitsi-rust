---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt
lang: kt
loc: 636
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
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
---
## Purpose

The VP9 K-SVC/flexible-mode projection context, in the RFC 7667 sense. It groups packets into pictures (one per picture ID, several spatial-layer frames each), decides per frame what to forward at the target quality index, and computes per-frame projections that rewrite SSRC, sequence number, timestamp, picture ID, and TL0PICIDX so layer and encoding switches are invisible to the receiver (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt:44-53). It implements the VP9 rows of docs/02-media-plane.md#4.4 and `doc/svc.md` (R-mx-007). Unlike the VP8 context, its unit of work is the picture, not the frame, because VP9 K-SVC superframes share a picture ID.

## In the system

`AdaptiveSourceProjection.getContext` constructs it for any `Vp9Packet` and re-seeds from the previous context's `RtpState` on every codec switch (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java:298-311). `PacketHandler.transformRtp` calls `rewriteRtp` and catches `RewriteException` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:73-96); `needsKeyframe` is gated on the target index by the caller (AdaptiveSourceProjection.java:194). It composes `Vp9PictureMap` (per-SSRC picture history), `Vp9Picture`/`Vp9Frame` (the records), `Vp9QualityFilter` (encoding/layer choice), and `Vp9FrameProjection` (the in-place rewriter). Wraparound RTP math comes from `RtpUtils`; extended picture-ID/TL0PICIDX math from `VpxUtils` (Vp9AdaptiveSourceProjectionContext.kt:23-33). The [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]] record covers the VP8 sibling; this record does not re-derive the shared trait.

## Behavior notes

1. State: one `Vp9PictureMap` per incoming SSRC (`vp9PictureMaps` HashMap), one shared `Vp9QualityFilter`, `lastVp9FrameProjection` seeded from the incoming `RtpState` as an empty (frame-less) projection, and `lastPicIdIndexResumption = -1` (Vp9AdaptiveSourceProjectionContext.kt:59-79).
2. `accept` is `@Synchronized`. It rejects non-VP9 packets with a warning, inserts the packet into its SSRC's map, and drops it when insertion returns null (a picture older than `PICTURE_MAP_SIZE`, a picture-ID-less packet, or a conflicting picture) (Vp9AdaptiveSourceProjectionContext.kt:81-92; Vp9PictureMap.kt:73-79).
3. Keyframe downgrade: for a new-frame keyframe of an SSRC not currently projected, if the next base-TL0 frame of that SSRC in the map was already decided against, the frame's `isKeyframe` is set to false — the bridge cannot enable that encoding from this frame (Vp9AdaptiveSourceProjectionContext.kt:96-107).
4. A new frame runs `Vp9QualityFilter.acceptFrame`. The frame is accepted only if the filter accepted it and `frameIsProjectable` holds: new SSRC, or `frame.index >= lastPicIdIndexResumption` — frames before the last resumption point cannot be projected for lack of counter space (Vp9AdaptiveSourceProjectionContext.kt:108-111, 223-226).
5. If projection creation throws, `isAccepted` is reset to false, so no accepted frame ever lacks a projection (Vp9AdaptiveSourceProjectionContext.kt:112-128).
6. `lastVp9FrameProjection` is replaced whenever the new projection's earliest projected sequence number is newer than the last projection's latest (Vp9AdaptiveSourceProjectionContext.kt:130-132).
7. Per-packet acceptance is `frame.isAccepted && frame.projection.accept(packet)`; the log distinguishes a closed projection, a missing projection, and a mismatch (Vp9AdaptiveSourceProjectionContext.kt:136-150).
8. Projection creation has four modes, selected in this order: encoding switch (frame's SSRC differs from the last projection's), reset (large jump flagged by the picture map), resumption (filter moved off suspended), in-encoding (Vp9AdaptiveSourceProjectionContext.kt:260-277).
9. Encoding switch (Vp9AdaptiveSourceProjectionContext.kt:282-360): asserts a keyframe; sets `lastPicIdIndexResumption = frame.index`; the projected sequence gap is `seqGap(prevFrame, frame)` when the initial packet is not start-of-frame (room for the unseen earlier packets), else 1, else a guess of 16 when no previous frame exists (:291-306); when the previous projected frame never saw its end, the gap grows by one and the previous projection is closed so the gap is never filled (:308-318); the timestamp delta is `3000 * max(1, Duration.between(created, receivedTime).dividedBy(33).seconds)`, defaulting to 3000 (:324-330); picture ID and TL0PICIDX continue from the last projection's values +1 when it had a frame, else copy the frame's own (:333-347); the projected SSRC always continues from the last projection (:352).
10. Resumption (Vp9AdaptiveSourceProjectionContext.kt:365-403): sets `lastPicIdIndexResumption`; projects the timestamp linearly using the last projection's timestamp delta over its own frame; increments picture ID and TL0PICIDX by 1; the sequence continues from the last projected sequence plus the gap between the initial packet and the previous frame's latest known sequence.
11. Reset (Vp9AdaptiveSourceProjectionContext.kt:408-447): applies the last projection's four deltas (sequence, timestamp, picture ID, TL0PICIDX, each measured against its own frame) linearly to the new frame.
12. In-encoding (Vp9AdaptiveSourceProjectionContext.kt:453-548): the reference frame is the previous accepted frame, else the next accepted frame, else the last projection's own frame (:459-480); the code then walks frame by frame from the reference to the target accumulating `seqGap(f1, f2)` forward or `-seqGap` backward, with `checkNotNull` failing loudly if the walk cannot reach the target (:500-530); projected fields are the reference projection's fields plus the timestamp, TL0PICIDX, picture-ID, and sequence gaps (:532-547).
13. `seqGap` collapse rules (Vp9AdaptiveSourceProjectionContext.kt:194-221): two unaccepted frames with consecutive picture IDs collapse to zero gap; an unaccepted earlier frame without a seen end decrements the gap by one (when above 1); an unaccepted later frame without a seen start likewise; any unaccepted earlier frame decrements once more (when above 0).
14. `needsKeyframe` is the quality filter's flag or "nothing has ever been projected" (Vp9AdaptiveSourceProjectionContext.kt:550-556).
15. `rewriteRtp` throws `RewriteException` for: a non-VP9 packet, a packet without picture ID, a frame aged off the map, or a frame without a projection; otherwise it delegates to the frame's projection (Vp9AdaptiveSourceProjectionContext.kt:558-580).
16. `rewriteRtcp` drops an SR whose sender SSRC differs from the last projected frame's SSRC; otherwise it rewrites the sender SSRC to the projected SSRC and shifts the SR RTP timestamp by the last projection's timestamp delta, writing only when the value changed (Vp9AdaptiveSourceProjectionContext.kt:582-603).
17. `getRtpState` returns the last projection's SSRC, latest projected sequence number, and timestamp (Vp9AdaptiveSourceProjectionContext.kt:605-609).
18. `getDebugState` reports per-SSRC picture-map sizes and the quality filter's state (Vp9AdaptiveSourceProjectionContext.kt:611-627).

## Rust design

`struct Vp9Context` implementing the `ProjectionContext` trait from the [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]] record, owned by `SourceProjection` in the endpoint task. Fields: `picture_maps: HashMap<u32, Vp9PictureMap>`, `quality_filter: Vp9QualityFilter`, `last_projection: Vp9FrameProjection`, `last_pic_id_index_resumption: i64`. Drop `@Synchronized`; single-owner access follows R-mx-006, as with the VP8 port.

- Keep the four creation modes as separate functions with the exact arithmetic of facts 9-13. All wraparound math goes through the ported `RtpUtils` and `VpxUtils`; none is reimplemented inline (R-mx-002: parse and rewrite only, never decode).
- The empty seed projection becomes a distinct variant (`Projection::Seed { ssrc, max_seq, max_ts }`) or `vp9_frame: Option<..>` — no fake `pictureId = 0` values. Facts 10-12's `!!` non-null assertions become typed errors (`MissingReferenceFrame`); log at error level and drop the packet, never panic the endpoint task.
- The `assert(frame.isKeyframe)` in the encoding switch becomes `debug_assert!` plus a graceful drop in release; upstream assertions can fire on malformed input.
- Fact 9's timestamp formula (`dividedBy(33).seconds`, then `max(1, ..) * 3000`) truncates in a specific way; extract it into a pure function and test it against upstream expectations (same caveat as the VP8 record's open question 1).
- The in-encoding map walk stays; it is bounded by the 500-picture window.

Faithful-port scope per docs/07-rust-port-architecture.md#3.3: every fact above is observable on the wire through the rewritten streams.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet in steady state — one HashMap get, one picture-map ring lookup by picture ID, one projection `accept` with comparisons; zero heap allocations for an existing frame; per new picture — one `Vp9Picture` (ArrayList) plus one `Vp9Frame` per spatial layer plus one `Vp9FrameProjection`; no data copies (rewrites are in place, fact 15); one monitor acquire per packet from `@Synchronized accept` plus the picture map's own; no syscalls; at 10x scale maps are bounded (500 pictures per SSRC, Vp9PictureMap.kt:142) so memory is flat.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Remove `@Synchronized` (context + picture maps); endpoint task owns the context | Removes two lock acquires per packet | low | The accept path is already ordered per endpoint (R-mx-006); the locks defend against nothing (docs/10#2 S3) |
| Fixed `SmallVec<[Option<Vp9Frame>; 4]>` for the picture's frame list, frames by value | Removes ArrayList growth and boxing per new picture | low | At most 8 spatial layers (Vp9QualityFilter.kt:486); heap churn per picture is pure waste (docs/10#2 S1) |
| Pool `Vp9FrameProjection` per context (slab) | Steady-state zero allocation per frame | medium | Fixed shape, bounded lifetime; pooling must respect the 500-picture retention or correctness breaks (docs/10#2 S1) |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt` (1849 loc; currently a worklist item). It covers K-SVC spatial switching, temporal filtering, encoding switches, resumption, and projection continuity — the golden oracle for facts 3-13. Port `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt` with the quality-filter record. Required fixtures under `rtp/`: VP9 K-SVC captures with picture IDs, spatial/temporal indices, scalability structures, and inter-layer dependency flags, plus captures with reordering for fact 13's unseen start/end adjustments. Risk is high, so the fixture set is the review gate (docs/11 section 3.1 rule 4).

## Open questions

1. `AdaptiveSourceProjection.getContext` selects this context for any `Vp9Packet`, yet `rewriteRtp` rejects packets without a picture ID with "should have been routed to generic projection context" (fact 15; AdaptiveSourceProjection.java:298-311). Whether picture-ID-less VP9 packets ever reach this context is unverified. resolved: the upstream test set does not exercise it — every packet built in Vp9AdaptiveSourceProjectionTest.kt carries a picture ID (assertions on `packet.pictureId` throughout, e.g. jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt:71, 149), so the reject branch stays defensive; keep upstream behavior.
2. Fact 9's `16` guess for an unseen first packet of a new encoding is heuristic; the upstream rationale is only the comment. No action needed beyond porting it exactly; flagged so a reviewer does not "fix" it. resolved: keep exactly — the guess and its comment live at jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt:299-302; there is no upstream test or config that parameterizes it.
