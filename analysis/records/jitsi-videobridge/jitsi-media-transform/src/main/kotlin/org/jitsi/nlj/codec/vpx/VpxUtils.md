---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt
lang: kt
loc: 90
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Picture.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameMap.java]]"
---

## Purpose

Rollover arithmetic for VP8/VP9 picture identifiers: shortest-path delta and delta application for 15-bit extended picture IDs and 8-bit TL0PICIDX (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vpx/VpxUtils.kt:19-89).

## In the system

This is the arithmetic behind R-mx-007 rewriting. The VP8 projection uses all four functions to compute projected picture IDs and TL0PICIDX when accepting frames after gaps (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java:236, 452-454, 487-494, 516-522, 562-563; .../cc/vp8/VP8Frame.java:410). The VP9 picture map uses them for picture-index continuity (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9PictureMap.kt). `SsrcCache` uses the TL0PICIDX pair when rewriting packets across SSRC switches (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt:647-711).

## Behavior notes

1. Masks: TL0PICIDX is 8 bits (0xff), extended picture ID is 15 bits (0x7fff) (VpxUtils.kt:24-29).
2. `getExtendedPictureIdDelta(a, b)` returns the shortest delta modulo 2^15, expressed as the number to add to b to reach a: raw diff, plus 2^15 when below -(2^14), minus 2^15 when above 2^14 (VpxUtils.kt:39-47). Worked example from the doc: delta(1, 32760) = 9 (VpxUtils.kt:33-37).
3. `applyExtendedPictureIdDelta(start, delta)` = (start + delta) and 0x7fff (VpxUtils.kt:56-57).
4. `getTl0PicIdxDelta(a, b)` returns 0 when either input is negative; -1 is the "tl0picidx not found" sentinel. Otherwise shortest delta modulo 2^8 with the same half-range rule (VpxUtils.kt:69-78).
5. `applyTl0PicIdxDelta(start, delta)` = (start + delta) and 0xff (VpxUtils.kt:87-88).

## Rust design

Free functions in `bridge::codec::vpx`: `extended_picture_id_delta(a: i32, b: i32) -> i32`, `apply_extended_picture_id_delta(start: i32, delta: i32) -> i32`, and the TL0PICIDX pair with identical `i32` signatures. Keep the -1 sentinel of fact 4 rather than switching to `Option`: callers pass raw parsed values where -1 already means absent, and the zero-delta-on-sentinel behavior is observable in projected output (R-mx-007). Port the signed-shift arithmetic exactly; document the b-to-a direction of fact 2, which is easy to invert. Pure integer math: no allocation, no I/O, no async.

## Performance opportunities

None applies. Four integer functions, no allocation, no copies, no locks, no syscalls; cost at any scale is constant (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/codec/vpx/VpxUtilsTest.kt` wholesale. It pins both deltas and applications across rollover, including the 32760 case and the -1 sentinel rows. No fixture needed; it is a pure-arithmetic test.

## Open questions

none
