---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt
lang: kt
loc: 231
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
---
## Purpose

`ParsedVideoPacket` for any RTP packet carrying an AV1 Dependency Descriptor header extension — the packet may be AV1, VP8, or VP9. It parses the descriptor against the stream's previous template dependency structure, keeps a stateless fallback when the full parse fails, exposes frame facts and decode-target info, and can re-encode the descriptor after modification. It also hosts the top-level helpers that turn a descriptor into an `RtpEncodingDesc` layer graph and the 6-bit template-id rollover arithmetic.

## In the system

`Av1DDParser.createFrom` builds it per packet with the prior structure from its history (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:48-57). `VideoParser` also builds it directly, both for packets whose payload type is neither VP8 nor VP9 and for VP8/VP9 packets failing `meetsRoutingNeeds` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt:97-108, 159-180). On the outgoing path, `HeaderExtStripper` retains the AV1 DD extension only for packets that are `Av1DDPacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt:20, 57). The jvb consumers rewrite descriptors in place: `Av1DDFrameProjection` applies template-id deltas and calls `reencodeDdExt` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt:117, 177); `SsrcCache` uses `getTemplateIdDelta`/`applyTemplateIdDelta` and `reencodeDdExt` when merging streams (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt:738-773). Descriptor encoding itself is [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]; this record does not re-derive it.

## Behavior notes

1. Construction from an `RtpPacket` requires the DD extension to be present (`requireNotNull`), parses the descriptor with the given prior structure, and on `Av1DependencyException` logs a warning and keeps `descriptor = null` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt:57-77).
2. `statelessDescriptor` is always available: the parsed descriptor when present, else `parser.parseStateless()` (Av1DDPacket.kt:78).
3. `frameInfo` comes from the full descriptor; a second guarded read maps a descriptor exception to null (Av1DDPacket.kt:79-87).
4. `isKeyframe` is `statelessDescriptor.newTemplateDependencyStructure != null` — matching the payload spec rule that the template structure is present only on the first packet of a coded video sequence (Av1DDPacket.kt:90-94).
5. `isStartOfFrame`/`isEndOfFrame` read the stateless subset (Av1DDPacket.kt:96-100). `meetsRoutingNeeds` is always true: a failed parse would have thrown in the constructor (Av1DDPacket.kt:102-103).
6. `layerIds` is `frameInfo?.dtisPresent` (decode-target indications) or the base fallback (Av1DDPacket.kt:105-107). `frameNumber` and `activeDecodeTargets` read the descriptors (Av1DDPacket.kt:109-113).
7. `clone()` deep-clones the descriptor; when the full descriptor is null it clones the stateless subset instead (Av1DDPacket.kt:121-134).
8. `reencodeDdExt()` re-serializes the descriptor into the header extension; when the extension is missing or its length no longer matches `descriptor.encodedLength`, it is removed and re-added at the new size (Av1DDPacket.kt:145-157).
9. `getScalabilityStructure(eid, baseFrameRate)` requires a full descriptor and delegates to the extension function below (Av1DDPacket.kt:136-142).
10. That extension function returns null when `activeDecodeTargetsBitmask` is absent — no decode targets, no structure (Av1DDPacket.kt:160-167).
11. Frame-rate model: count templates per (spatial, temporal) id, skipping templates with no inter-picture dependency (likely key frames or same-picture templates); prefix-sum per spatial layer; `maxFrameGroup` is the largest cumulative count (Av1DDPacket.kt:169-193).
12. Per active decode target (bit set in the bitmask): height is `min(width, height)` from `maxRenderResolutions` or -1; frame rate is `baseFrameRate * layerCounts[dt.spatialId][dt.temporalId] / maxFrameGroup`; each becomes an [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDRtpLayerDesc.kt]] (Av1DDPacket.kt:197-209).
13. `containsDecodeTarget(dt)` is a bitmask bit test (Av1DDPacket.kt:213).
14. `getTemplateIdDelta(a, b)` is `(a - b + 64) % 64` and `applyTemplateIdDelta(start, delta)` is `(start + delta) % 64` — shortest-path 6-bit rollover arithmetic (Av1DDPacket.kt:215-231).

## Rust design

`struct Av1DdPacket { rtp: RtpPacketView, ext_id: u8, descriptor: Option<Av1DependencyDescriptor>, stateless: StatelessSubset, frame_info: Option<FrameInfo> }`. The constructor returns `Result`/`Option` instead of throwing: a missing extension is a caller bug (upstream `requireNotNull`), a descriptor parse failure degrades to the stateless subset exactly as facts 1-3 describe. `reencode_dd_ext` mutates the header-extension block in place when the length matches, else removes and re-appends — this must keep the wire byte layout identical (docs/10 S4). `get_scalability_structure` becomes a free function over the parsed descriptor, writing `Av1DDRtpLayerDesc` values into a caller-owned slab; the skip-intra-templates rule, prefix sums, min(w,h) height, and the `maxFrameGroup` divisor (facts 11-12) are wire-visible. The 6-bit helpers (fact 14) are two `u8` free functions with unit tests. Descriptor encode/decode lives with the header-extension port; this record consumes its API.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet — one descriptor parse result plus the stateless subset fallback on failure; `clone()` deep-clones the descriptor (fact 7); copies — the reencode path can remove and re-add the extension (fact 8); locks/syscalls — none; at 10x — descriptor parsing per packet is the cost; the SS decode runs per structure change only.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Clone the descriptor by value from a plain struct (no deep object graph) | Removes deep-clone allocations per forwarded packet | low | `clone()` re-walks the descriptor object graph today (Av1DDPacket.kt:121-134); a value struct copy is O(1) allocations (docs/10#2 S1) |
| Grow the DD extension in place when the new length fits the reserved padding, instead of remove+re-add | Avoids shifting the extension block on reencode | medium | Remove+re-add rewrites the extension area and moves later extensions (Av1DDPacket.kt:151-156); in-place growth keeps the buffer untouched when possible (docs/10#5 item 2) |

## Tests and fixtures

Port `Av1DDPacketTest.kt`: hex sample packets including a non-scalable keyframe, a scalable keyframe with a 9-layer L3T3 structure, following packets that change the active decode targets, and chained structure sources (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacketTest.kt:95-231). Also port `Av1DDAdaptiveSourceProjectionTest.kt` for `reencodeDdExt` and the template-delta helpers (facts 8, 14). Fixtures under `rtp/`: the test's DD payloads as hex plus one descriptor with an active-decode-target change. Risk high: these fixtures are the review gate.

## Open questions

1. Whether `layerIds` from `frameInfo.dtisPresent` can list multiple indexes for one packet (multi-DT frames); the base `layerIds` fallback shape then matters for pricing. resolved: yes — `dtisPresent` is the list of every decode-target index whose DTI is not NOT_PRESENT (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt:878-880), and any frame rendered into more than one decode target (the normal case in an L3T3-style structure, where each template's `dti` list spans all targets, Av1DependencyDescriptorHeaderExtension.kt:828-836) yields multiple indexes; the base-class fallback (Av1DDPacket.kt:105-107) only fires when `frameInfo` is null, so pricing must treat multi-element `layerIds` as the common case, not an edge.
