---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt
lang: kt
loc: 400
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
---
## Purpose

The mutable record for one incoming VP9 frame: one spatial layer of one picture. It captures the frame's RTP identity (SSRC, timestamp, sequence-number range) and its VP9 descriptor fields (layers, reference flags, picture ID, TL0PICIDX), and grows as later packets of the frame arrive (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt:24-35).

## In the system

`Vp9Picture` constructs one frame per spatial layer and feeds it packets (Vp9Picture.kt:38, 110-112); `Vp9PictureMap` walks frames for the context's neighbor queries (Vp9PictureMap.kt:205-273); `Vp9QualityFilter` reads the descriptor fields and writes `isAccepted` (Vp9QualityFilter.kt:100-120); the context mutates `isKeyframe` on downgrade and attaches the `projection` (Vp9AdaptiveSourceProjectionContext.kt:96-133). The class is the VP9 analogue of [[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]'s record, but the identity is (SSRC, timestamp, spatial layer) instead of picture ID alone, because a VP9 picture spans spatial layers.

## Behavior notes

1. Identity fields are final: SSRC, timestamp, temporal layer, spatial layer, the four SVC descriptor flags (`isUpperLevelReference`, `isSwitchingUpPoint`, `usesInterLayerDependency`, `isInterPicturePredicted`), picture ID, picture-ID index, and TL0PICIDX (Vp9Frame.kt:36-134). Mutable state: earliest/latest known sequence numbers, `seenStartOfFrame`/`seenEndOfFrame`/`seenMarker`, `isKeyframe`, `numSpatialLayers`, `projection`, `isAccepted` (Vp9Frame.kt:126-179).
2. The packet constructor copies the packet's fields; `numSpatialLayers` comes from the packet's scalability structure, -1 when absent (Vp9Frame.kt:192-211; Vp9Packet.kt:175).
3. An init assertion checks `(index and 0x7fff) == pictureId`, binding the 15-bit picture ID to its rollover-extended index (Vp9Frame.kt:187-190; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:24).
4. `addPacket` requires a matching packet, widens the sequence range with `isOlderThan`/`isNewerThan`, latches start/end/marker flags, and refreshes `numSpatialLayers` when the packet carries a scalability structure (Vp9Frame.kt:220-241). The doc note assumes duplicates were removed upstream by `PaddingTermination` (Vp9Frame.kt:214-218).
5. `isTL0` treats unknown temporal layer (-1) as base layer: `temporalLayer <= 0` (Vp9Frame.kt:243-248).
6. `matchesFrame` is same SSRC, same timestamp, same spatial layer index (Vp9Frame.kt:284-285). This is the frame-grouping key the whole package relies on.
7. `validateConsistency` throws a `RuntimeException` listing every mismatched field when a packet that matched the frame disagrees on temporal layer, TL0PICIDX, picture ID, or any of the four descriptor flags (Vp9Frame.kt:297-379). The picture map only logs the exception (Vp9PictureMap.kt:107-111).
8. `isImmediatelyAfter` orders frames within a picture and across pictures: picture-ID delta 0 means same picture and `spatialLayer == other.spatialLayer + 1`; delta 1 means next picture and wraps spatial layer 2 back to 0; anything else is false. The layer count 2 is hard-coded (Vp9Frame.kt:385-399).
9. `effectiveSpatialLayer` maps an absent layer index (-1) to 0 (Vp9Frame.kt:182-185).

## Rust design

`struct Vp9Frame` with the identity fields immutable and the mutable state grouped: `struct Vp9Frame { identity: FrameIdentity, seq: SeqRange, flags: FrameFlags, num_spatial_layers: i32, projection: Option<Vp9FrameProjection>, is_accepted: bool, is_keyframe: bool }`. `FrameIdentity` holds SSRC, timestamp, layers, descriptor flags, picture ID, index, TL0PICIDX; derive `PartialEq` for fact 6's matching. No async, no I/O, no locks — the endpoint task owns it (R-mx-006).

- Fact 3's assertion becomes a `debug_assert!` plus a typed constructor error in release; a malformed stream must not panic the endpoint.
- Fact 7's `RuntimeException` becomes a typed `Inconsistent` error returned to the picture map, which logs and continues (same handling as upstream, fact 7).
- Fact 8's hard-coded spatial layer count of 2 is upstream behavior; port it exactly, with a unit test pinning it, so a later generalization is a conscious change.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet — one `addPacket` call with two comparisons and possible flag writes; zero allocations; no copies (the payload is never touched); no locks; no syscalls. The only cost is the frame allocation per new spatial layer, covered by the context record's pooling row. Technique S1 (fixed-shape records by value in the picture's frame list) applies via the context record.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Plain `Copy`-able flag set and by-value storage inside the picture's frame list (see context record) | One heap pointer less per frame; cache-local walks in `PictureHistory::find` | low | Fixed shape, bounded count (max 8 layers, Vp9QualityFilter.kt:486); indirection buys nothing (docs/10#5 item 1) |

## Tests and fixtures

No dedicated upstream test targets this class alone; it is exercised through `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt` (the worklist test item). That is the written reason for the single indirect entry in `tests_to_port` (docs/11 section 3.1 rule 2). No dedicated fixture: the shared VP9 `rtp/` fixtures of the context record cover it.

## Open questions

1. Fact 8 hard-codes two decoded spatial layers (wrap from layer 2 to 0). Whether any production encoder sends more than the 180p/360p/720p K-SVC pair this implies; the upstream test file would show it. resolved: the upstream test set exercises only the two-layer pattern — Vp9AdaptiveSourceProjectionTest.kt drives its streams with 180p/360p K-SVC pairs (see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.md and the test file, jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt), so the port keeps the hard-coded two-layer wrap; a third spatial layer remains unsupported as upstream.
