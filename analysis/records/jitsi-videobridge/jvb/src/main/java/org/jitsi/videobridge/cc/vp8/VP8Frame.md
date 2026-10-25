---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java
lang: java
loc: 412
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8QualityFilter.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
---
## Purpose

Aggregates the RTP/VP8 facts of one incoming VP8 frame: SSRC, timestamp, the sequence-number range seen so far, start/end-of-frame flags, temporal layer, picture ID, TL0PICIDX, keyframe status, and the frame's acceptance and projection records (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java:24-36). It is the unit the VP8 frame map stores and the quality filter and projection code reason over.

## In the system

Constructed by `VP8FrameMap.insertPacket` when a packet starts a new frame, then extended by `VP8Frame.addPacket` for every further packet of that frame (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java:127-185; VP8Frame.java:113-126, 135-158). `VP8AdaptiveSourceProjectionContext` reads and mutates it: keyframe downgrade, quality-filter input, decodability walk, projection attachment, and per-packet acceptance (VP8AdaptiveSourceProjectionContext.java:283-335, 343-378). `VP8FrameProjection` holds a back-reference to it for `matchesFrame` checks (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java:191-208). Instances are not thread-safe by design (VP8Frame.java:30-33); access is serialized by the owning context.

## Behavior notes

1. Identity of a frame is (SSRC, RTP timestamp): `matchesFrame` compares exactly those two fields, not picture ID (VP8Frame.java:323-333).
2. The constructor snapshots per-packet facts from the first-seen `Vp8Packet`: earliest=latest=that sequence number, start/end flags, TL0PICIDX, keyframe flag, picture ID, temporal layer (VP8Frame.java:113-126).
3. `addPacket` throws `IllegalArgumentException` on a non-matching packet, then widens the sequence-number range with wraparound-safe comparisons and latches the start/end flags (VP8Frame.java:135-158). It assumes every packet arrives at most once; upstream names `PaddingTermination` as the filter that guarantees this (VP8Frame.java:129-133).
4. `isKeyframe` is mutable. The VP8 context downgrades a keyframe to false when the next TL0 frame of a new SSRC was already dropped (VP8Frame.java:169-175; VP8AdaptiveSourceProjectionContext.java:285-297).
5. `isTL0` treats temporal layer <= 0 as base layer, so frames with an unknown temporal layer (-1) count as TL0 (VP8Frame.java:186-192).
6. `accepted` and `projection` are set once by the context after the quality-filter decision; `projection` stays null for rejected frames (VP8Frame.java:98-106; VP8AdaptiveSourceProjectionContext.java:308-325).
7. `validateConsistency` compares temporal layer, TL0PICIDX, and picture ID of a packet against the frame and throws with a built diagnostic string on mismatch. `VP8FrameMap.doFrameInsert` calls it for every inserted packet but only logs the failure (VP8Frame.java:335-401; VP8FrameMap.java:68-79).
8. `isImmediatelyAfter` uses extended picture-ID delta == 1 via `VpxUtils.applyExtendedPictureIdDelta` (VP8Frame.java:403-411; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt:57).
9. `matchesSSRC` overloads compare against another frame or a packet (VP8Frame.java:291-321).

## Rust design

`struct Vp8Frame` in `bridge::cc::vp8`, plain data plus the two decision fields:

```rust
struct Vp8Frame {
    ssrc: u32,
    timestamp: u32,
    earliest_known_seq: u16,
    latest_known_seq: u16,
    seen_start: bool,
    seen_end: bool,
    temporal_layer: i8,
    picture_id: i16,   // -1 sentinel kept upstream-style
    tl0_pic_idx: i16,
    is_keyframe: bool, // mutable: the context downgrades it (fact 4)
    accepted: bool,
    projection: Option<Vp8FrameProjectionRef>,
}
```

Frames live inside `Vp8FrameMap`'s ring; the projection back-reference becomes an index or `Arc` chosen by the frame-map record (not re-derived here). `add_packet` returns `Result<(), FrameMismatch>` instead of throwing; the caller logs and continues, matching fact 7's behavior. `validate_consistency` returns `Result<(), String>`; build the diagnostic string only on the error path so the happy path stays allocation-free. Keep the -1 sentinel semantics of picture ID exactly (`Vp8Packet.getPictureId() == -1` gates context selection upstream; AdaptiveSourceProjection.java:262-263).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one `VP8Frame` allocation per new frame (not per packet); `addPacket` allocates nothing; `validateConsistency` allocates a `StringBuilder` only on mismatch (VP8Frame.java:355, on the error path); no locks inside the class (serialization comes from the owning context); no syscalls; at 10x scale, frames per SSRC are bounded by the 500-entry map (VP8FrameMap.java:36).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store frames by value in the frame-map ring (no boxed objects, no per-frame heap alloc beyond ring storage) | Removes one heap allocation per frame and pointer chasing on every lookup | low | Fixed-shape records in a fixed-capacity ring; heap churn buys nothing (docs/10#2 S1) |

## Tests and fixtures

Port `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java`; it constructs VP8 streams packet-by-packet, so frame aggregation, range widening, and the consistency checks are all exercised through the public context API (test file 983-1208 contains the packet generator). Fixture need: `rtp/` VP8 packet captures with picture IDs, TL0PICIDX, and start/end markers so golden rewrites can be diffed.

## Open questions

1. Whether real streams ever hit the `validateConsistency` failure path often enough that the warn log needs sampling in Rust. blocked: needs a real capture replayed through the ported map to count mismatches — a runtime measurement with no static substitute; revisit with the `rtp/vp8-simulcast/` fixture replay.
