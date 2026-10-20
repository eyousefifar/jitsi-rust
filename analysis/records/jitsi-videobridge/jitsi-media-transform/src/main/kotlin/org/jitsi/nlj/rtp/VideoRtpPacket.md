---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt
lang: kt
loc: 44
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/VideoCodecParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
---

## Purpose

The type tag for "this RTP packet carries video, but no codec-specific data has been parsed yet". It adds one mutable field, `encodingId`, and the `layerIds` accessor that the bitrate machinery uses to name a packet's layer. Downstream nodes branch on the type to run video-only logic, and the codec parsers upgrade it to a `ParsedVideoPacket` subclass.

## In the system

`RtpParser` re-types a parsed `RtpPacket` into `VideoRtpPacket` when the payload type maps to video (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:58). Subclasses: `ParsedVideoPacket` and its codec packets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt:29) and `PaddingVideoPacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt:26). Type checks gate the video receive pipeline: the receive-pipeline predicate (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:247), `VideoMuteNode` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt:14), `TccSeqNumTagger` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:47), outgoing stats (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt:55), the retransmission cache default predicate (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:32), and `BitrateCalculator` casts (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:79). `encodingId` gets stamped by the video quality layer lookup (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt:51), and `layerIds` feeds the encoding-id computation (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:186). This is the parse-only ladder rung of R-mx-002.

## Behavior notes

1. Open class extending `RtpPacket`, adding one field: mutable `encodingId: Int`, defaulting to `RtpLayerDesc.SUSPENDED_ENCODING_ID` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt:26-32). The constant is -1 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:223).
2. `layerIds` is open and returns `listOf(0)` — a fresh single-element list on every access; codec subclasses override it (VideoRtpPacket.kt:34).
3. `toString` appends `, EncID=<encodingId>` to the parent's string (VideoRtpPacket.kt:36).
4. `clone()` allocates a new buffer with `BYTES_TO_LEAVE_AT_START_OF_PACKET` headroom, copies the packet in at that offset, preserves `encodingId`, and runs the `postClone` hook (VideoRtpPacket.kt:38-43; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:620).

## Rust design

Same flattening as the audio leaf ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]], docs/07-rust-port-architecture.md#4): one packet struct with `PacketKind::Video { encoding_id: i32 }`; "not yet parsed" versus a codec-parsed packet becomes an optional parsed-info payload rather than a subclass. `layerIds` becomes a method returning a fixed slice or small inline array (`&[0]` base case), so fact 2's per-access allocation disappears by construction. `clone()` keeps the pooled-buffer clone with the 10-byte headroom rule of fact 4, because RTX rewriting and SRTP tagging depend on the headroom (docs/10-performance-playbook.md#2 S1). The `-1` encoding id stays `i32` so `SUSPENDED_ENCODING_ID` arithmetic is unchanged.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) one wrapper object per re-type and one `listOf(0)` per `layerIds` access; the variant model removes the wrapper, a static slice removes the list. (2) `clone()` copies the whole packet into a fresh pooled buffer; genuine copies stay pooled (S1). (3) no locks. (4) no syscalls. (5) at 10x scale the wrapper and list churn is pure garbage-collector pressure on the hottest path. (6) S1 and S4.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static fixed-size layer array instead of `listOf(0)` per access | Zero allocation per layer lookup on the video hot path | low | docs/10#2 S1: the base value is a constant; heap-allocating it per packet is pure waste |
| Variant tag instead of wrapper subclass for the video re-type | Zero allocation and zero copy per parsed video packet | low | docs/10#2 S1/S4: same argument as the audio leaf record |

## Tests and fixtures

No dedicated upstream unit test exists for this class; that is the written reason for the indirect list. `PaddingVideoPacketTest` exercises the subclass clone path (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt) and `VideoBitrateCalculatorTest` constructs raw `VideoRtpPacket`s (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt:271); the encoding-id stamping itself is covered by `VideoQualityLayerLookupTest.kt`. No fixtures needed.

## Open questions

- none
