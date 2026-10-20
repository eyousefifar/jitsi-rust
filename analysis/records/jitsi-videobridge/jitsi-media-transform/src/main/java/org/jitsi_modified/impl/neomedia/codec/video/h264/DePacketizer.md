---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/DePacketizer.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/DePacketizer.java
lang: java
loc: 114
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: [R-mx-002]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
---

## Purpose

Static H.264 RTP payload inspection. The single public method `isKeyFrame` decides whether a payload holds a keyframe-related NAL unit. It handles single NAL, STAP-A, and FU-A packets. It parses only; it never rebuilds NAL units (R-mx-002).

## In the system

No caller exists. A repo-wide grep for `codec.video.h264` finds only the package's own files (verified: package declarations and the static import at jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/DePacketizer.java:20). The receive path routes H264 through `VideoParser`'s generic branch, which returns the packet unparsed (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:110-126). The projection then forwards without keyframe detection and relies on receiver PLI/FIR (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java:156-164). docs/02-media-plane.md#3.5 lists H264 as "generic - passage" (docs/02-media-plane.md:81).

## Behavior notes

1. `isKeyFrame` checks buffer bounds, masks the first payload byte with `kTypeMask`, and dispatches: FU-A goes to `parseFuaNaluForKeyFrame`, everything else to `parseSingleNaluForKeyFrame` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/DePacketizer.java:47-73).
2. FU-A path: keyframe iff the NAL type in the second header byte is IDR (`kIdr` = 5); requires `len >= 2` (DePacketizer.java:79-85).
3. Single/STAP-A path: for STAP-A (`kStapA` = 24), requires `len > 3`, validates inner NALU lengths with `verifyStapANaluLengths`, then reads the first aggregated NAL type. Keyframe iff that type is IDR, SPS (7), PPS (8), or SEI (6) (DePacketizer.java:91-113).
4. Error paths log and return `false`; nothing throws (DePacketizer.java:99-108).

## Rust design

Drop. This class is dead code on the upstream media path: nothing constructs or calls it, and the stock bridge handles H264 as generic passage without keyframe detection (facts above). Porting it would add behavior stock Jitsi does not have, and skipping it changes no wire-visible behavior for a stock client. If H264-aware filtering is ever wanted, revive the logic from this record plus [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264.java]] as free functions over `&[u8]` returning `Option`, with no allocation.

## Performance opportunities

None applies. The code never runs on the upstream packet path, so there is nothing to measure or optimize (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

None. The drop decision removes the port need. `H264Test.java` covers only the H264 constants helper, not this class (jitsi-videobridge:jitsi-media-transform/src/test/java/org/jitsi_modified/impl/neomedia/codec/video/h264/H264Test.java:21-23).

## Open questions

None.
