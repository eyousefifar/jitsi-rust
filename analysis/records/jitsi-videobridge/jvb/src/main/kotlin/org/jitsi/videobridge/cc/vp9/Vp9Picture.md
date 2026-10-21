---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt
lang: kt
loc: 212
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
---

## Purpose

Groups the frames of one incoming VP9 picture: the spatial layers that share an SSRC, timestamp, and picture ID (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt:24-31). It owns the per-spatial-layer frame list and exposes picture-level fields derived from the first and last frames.

## In the system

Only `Vp9PictureMap` (via `PictureHistory.insert`) constructs instances and feeds them packets; the context consumes the resulting `PacketInsertionResult` (Vp9PictureMap.kt:116-118, 183-196; Vp9AdaptiveSourceProjectionContext.kt:92-96). `PictureHistory.doFind` iterates the frame list by spatial-layer index during neighbor queries (Vp9PictureMap.kt:255-271). Not thread-safe by design; all access is behind the picture map's `@Synchronized` (Vp9Picture.kt:28).

## Behavior notes

1. Construction puts the first packet's frame at its effective spatial layer index; the list is sparse — `frames` is an `ArrayList<Vp9Frame?>` extended with null fillers by `setAndExtend` (Vp9Picture.kt:32-45; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt:56).
2. Picture-level fields delegate: `ssrc`, `timestamp`, `temporalLayer`, `earliestKnownSequenceNumber`, `pictureId`, `index`, `tl0PICIDX` from the first non-null frame (lowest sid); `latestKnownSequenceNumber` from the last non-null frame (Vp9Picture.kt:51-89).
3. `addPacket` requires `matchesPicture`; an existing frame at the packet's sid absorbs the packet (`isNewFrame` false), otherwise a new `Vp9Frame` is created at that sid (`isNewFrame` true) (Vp9Picture.kt:98-115).
4. `matchesPicture` is same SSRC and same timestamp — picture ID equality is implied because the map indexes by picture ID (Vp9Picture.kt:138; Vp9PictureMap.kt:86-92).
5. `validateConsistency` delegates to the frame when one exists at the packet's sid; otherwise it compares the picture-level temporal layer, TL0PICIDX, and picture ID and throws a `RuntimeException` listing mismatches (Vp9Picture.kt:150-190).
6. `isImmediatelyAfter` compares extended picture IDs with delta +1 (Vp9Picture.kt:196-197).
7. `PacketInsertionResult` carries the frame, the picture, `isNewFrame`, and `isReset` (default false); the picture map sets `isReset` on large jumps (Vp9Picture.kt:200-212; Vp9PictureMap.kt:80-84).

## Rust design

`struct Vp9Picture { frames: SmallVec<[Option<Vp9Frame>; 4]>, }` with `frame(sid) -> Option<&Vp9Frame>`, `add_packet`, `matches_picture`, `validate_consistency`. Picture-level getters compute from the first/last `Some` entry exactly as upstream (fact 2); no cached copies. `PacketInsertionResult` becomes a small struct in the same module. No async, no locks; the map owns pictures on the endpoint task (R-mx-006). The sparse-list semantics of fact 1 must be kept: `frames[sid]` is indexed by spatial layer, and lookups skip holes.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet — one sid lookup and either an `addPacket` or one frame construction; no copies, no locks, no syscalls. The only allocation is the frame per new spatial layer and the list growth on first sight of a higher sid. Technique S1 applies: the fixed-capacity inline vector replaces the ArrayList growth and the boxed nullable slots.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `SmallVec<[Option<Vp9Frame>; 4]>` instead of `ArrayList<Vp9Frame?>` | Zero heap for the common 1-3 spatial layers; contiguous iteration in `doFind` | low | Max 8 VP9 layers (Vp9QualityFilter.kt:486); heap indirection per picture is unearned (docs/10#5 item 1) |

## Tests and fixtures

No dedicated upstream test; pictures are exercised through `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt` (multi-sid superframe grouping, sparse sid arrival). That is the written reason for the single indirect `tests_to_port` entry (docs/11 section 3.1 rule 2). No dedicated fixture; the context record's shared VP9 captures cover it.

## Open questions

none
