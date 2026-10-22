---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt
lang: kt
loc: 242
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
---

## Purpose

Acceptance test for `Av1DDPacket`: parses five hex-captured AV1 dependency-descriptor packets and checks the decoded descriptor and scalability structure (SSRC, layer table with dt/height/frameRate).

## In the system

Acceptance check for the `Av1DDPacket` and `Av1DDRtpLayerDesc` records. The expected structures are `RtpEncodingDesc` values over `Av1DDRtpLayerDesc`; the same vectors feed the AV1 projection tests in jvb.

## Behavior notes

1. Five captured packets with inline hex: non-scalable keyframe (1 layer: dt 0, 270p, 30 fps), its follower, a scalable keyframe (3x3: 180/360/720p at 7.5/15/30 fps), a follower changing available DTs (structure shrinks to 3 temporal layers), and a temporally-scalable portrait keyframe (720x1280, layers read height 720) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:57-116, 118-194).
2. Parsing a follower needs the structure learned from the stream's keyframe: the test parses the `structureSource` packet first and passes its structure into the follower's `Av1DDPacket` constructor (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:200-211).
3. Assertions per packet: `primarySSRC`, layer count, and per-layer `layerId`, `index`, `dt`, `height`, `frameRate` against the expected table; packets whose descriptor carries no template dependency structure must yield `getScalabilityStructure() == null` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:213-232).
4. The AV1 DD header extension id is 11 in every capture (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:239-241).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::av1_dd::tests` behind the `Av1DDPacket` port. Port the five hex vectors as `const` byte arrays with their expected layer tables. The structure-chaining rule (fact 2) and the portrait height pick (fact 1, last packet) are the acceptance checks for the descriptor decoder.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `Av1DDPacket` record's `tests_to_port`. Vector extracts worth porting: the five full hex packets (lines 61-72, 86-100, 123-134, 141-152, 166-179), extension id 11, and the 1/9/3-layer expected tables (lines 74-79, 104-115, 154-161, 181-191). No binary fixtures.

## Open questions

The upstream comment notes the frame-rate calculation for the portrait packet may be wrong upstream (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:184-186). Port must reproduce observed behavior; flag if the AV1 spec disagrees.
