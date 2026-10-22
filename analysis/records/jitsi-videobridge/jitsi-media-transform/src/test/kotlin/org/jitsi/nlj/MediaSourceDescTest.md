---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt
lang: kt
loc: 259
kind: test
priority: 2
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
---

## Purpose

Tests `MediaSourceDesc` construction and the dependency-aware `getBitrate` walk over its layer tree: 3 simulcast encodings (SSRCs 0xdeadbeef, 0xcafebabe, 0x01234567) times 3 Vpx temporal layers.

## In the system

Acceptance check for the `MediaSourceDesc` and `RtpLayerDesc` records. It builds the source with the same factory logic as jitsi-videobridge's `MediaSourceFactory` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:110-250) and injects rates with a `FakeBitrateTracker` that encodes the layer id into its rate (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:253-259).

## Behavior notes

1. A source with 3 encodings of 3 layers reports 9 layers, `hasRtpLayers`, `numRtpLayers` = 9, and matches its first SSRC (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:41-52).
2. Non-top layers of the first two encodings and the top layer of the last encoding get rates `1 shl (i*3+j)` bps; other layers stay at 0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:69-77).
3. `getBitrate` sums a layer's rate with its spatial and temporal dependencies: index(0,0,1) is 2+1, index(1,0,1) is 16+8 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:81-96).
4. When a layer's own rate is 0, the walk falls back to the next-lower non-zero layer: index(2,0,0) and (2,0,1) return 24 bps from layer 5, index(2,0,2) returns 256 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourceDescTest.kt:98-105).

## Rust design

`decision: port`. Target `crates/bridge::media::source_desc::tests` behind the `MediaSourceDesc` port. Port the 3x3 tree builder (dependencies: spatial-1, temporal-1, or both) and the `1 shl (i*3+j)` rate scheme; fact 4's fall-through rule is the load-bearing assertion for allocator rate sums (R-mx-004). Replace the subclassed fake tracker with a test `BitrateTracker` implementation or a injected rate closure.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: SSRC set, the 9-bitrate expectation table at lines 85-105, and the layer-dependency graph of lines 138-181. Height ladder 180/360/720 and frameRate doubling per temporal layer are builder details worth keeping. No wire fixtures.

## Open questions

none
