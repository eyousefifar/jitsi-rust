---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt
lang: kt
loc: 40
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9PacketTest.kt"
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
---

## Purpose

The abstract contract for a video RTP packet that has been codec-parsed: it exposes frame-boundary facts (`isKeyframe`, `isStartOfFrame`, `isEndOfFrame`) and a routing preference (`meetsRoutingNeeds`). It carries no state itself; each codec subclass computes the properties from its parsed descriptor.

## In the system

`VideoParser` parses an unknown `VideoRtpPacket` into a concrete subclass (`Vp8Packet`, `Vp9Packet`, `Av1DDPacket`) chosen by payload type and header-extension presence (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:154-163). The subclasses: Vp8Packet.kt:45, Vp9Packet.kt:47, Av1DDPacket.kt:35. `BitrateCalculator` reads `(videoRtpPacket as? ParsedVideoPacket)?.isKeyframe` for keyframe accounting (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:90). Keyframe detection feeds the keyframe-request and routing machinery of docs/02-media-plane.md (R-mx-007 parse-only rule, R-mx-002 codec-parse-only).

## Behavior notes

1. The class is abstract with four abstract members: `isKeyframe`, `isStartOfFrame`, `isEndOfFrame`, `meetsRoutingNeeds()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt:24-39).
2. It extends `VideoRtpPacket` and passes through the `encodingId` (ParsedVideoPacket.kt:24-29; the encoding id defaults to suspended, VideoRtpPacket.kt:26-32).
3. `meetsRoutingNeeds` exists because a packet can parse more than one way — the upstream doc comment names VP8/VP9 payload that also carries an AV1 dependency-descriptor extension — and lets the parser pick the parse the routing layer needs (ParsedVideoPacket.kt:35-39; VideoParser.kt:154-163).

## Rust design

No trait object and no extra struct. The parsed facts become plain fields on the single packet struct of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]: once `VideoParser` runs, the packet carries `parsed_video: ParsedVideoFacts { is_keyframe: bool, is_start_of_frame: bool, is_end_of_frame: bool, meets_routing_needs: bool }`, and the codec-specific descriptor lives in the `parsed` sidecar variant (`Vp8`, `Vp9`, `Av1Dd`). This keeps the check in `BitrateCalculator` a field read instead of a downcast (BitrateCalculator.kt:90). Parse-only: no descriptor is ever decoded further (R-mx-002). The multi-parse choice (fact 3) becomes explicit in `VideoParser`: parse both ways, prefer the one whose `meets_routing_needs` is true — port that preference rule exactly.

## Performance opportunities

None applies to this file beyond what the flattened model already wins. Checklist (docs/10-performance-playbook.md#5): (1) upstream allocates one subclass wrapper per parsed packet; the variant fields are free. (2) No copies here. (3) No locks. (4) No syscalls. (5) Parse cost itself belongs to the codec-packet records. (6) The S1/S4 wins are recorded in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]].

## Tests and fixtures

Port the codec packet tests listed in `tests_to_port`; they assert `isKeyframe`/frame-boundary values per codec, which is this contract's behavior surface. VP8 coverage lives in the `jitsi_modified` DePacketizer tests recorded separately. No fixtures needed; the codec test vectors are self-contained.

## Open questions

- The exact `meetsRoutingNeeds` semantics per subclass (Av1DDPacket returns true when its dependency descriptor parsed; `unverified`) — resolve when the three codec-packet records are written.
