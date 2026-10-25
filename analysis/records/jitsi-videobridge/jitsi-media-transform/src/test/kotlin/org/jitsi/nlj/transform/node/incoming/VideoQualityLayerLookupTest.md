---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt
lang: kt
loc: 70
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/vp8-packet-with-ext.bin"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
---
## Purpose

Negative-path test for `VideoQualityLayerLookup`: a VP8 packet arriving with no encoding signaled must not be forwarded.

## In the system

Tests `VideoQualityLayerLookup.onOutput`/`processPacket` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]). `onOutput` fails the test if called.

## Behavior notes

1. With no encoding signaled for the packet's SSRC, the node swallows the packet: the output callback never fires (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt:60-69).
2. The test packet is a literal VP8 RTP frame: header `0x90 0x64 0x40 0x97`, timestamp 0xe8671 01e (3899068446), SSRC 0xa89c2ac5 (2828806853), one `be:de` extension block, 24 zero payload bytes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookupTest.kt:35-52).
1. Structure (citation-gate pass, grep-verified): the file declares `VideoQualityLayerLookupTest` (VideoQualityLayerLookupTest.kt:29).

## Rust design

Port as `crates/bridge::pipeline::video_quality_layer_lookup::tests`. Promote the literal byte array into a `rtp/` fixture so other VP8 tests reuse it. Assert no-forward via an output sink that records nothing.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::video_quality_layer_lookup::tests`. Fixture needed: the literal VP8 packet bytes above, saved as `rtp/vp8-packet-with-ext.bin`. The upstream suite only covers the no-signaling path; the Rust port should add the signaled-path assertions from the source record.

## Open questions

none
