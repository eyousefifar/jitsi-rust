---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt
lang: kt
loc: 303
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
---

## Purpose

Tracks the RTP-level and AV1-dependency-descriptor state of one incoming AV1 frame: sequence-number span, start/end/marker flags, frame info, template id, structure, frame number and its unwrapped index. The quality filter and the frame map read it; the projection writes accept state onto it. It is the AV1 analogue of the VP8 `VP8Frame`.

## In the system

Only `Av1DDFrameMap.FrameHistory.insert(packet)` constructs it, one per new frame (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt:182-186). `Av1DDAdaptiveSourceProjectionContext` reads and mutates it on accept (`isAccepted`, `isKeyframe`, `projection`) and re-parses late-arriving structures (Av1DDAdaptiveSourceProjectionContext.kt:96-134, 187-219). `Av1DDQualityFilter` decides per frame (Av1DDQualityFilter.kt:100-129) and walks `frameInfo.fdiff` dependencies through the map (Av1DDQualityFilter.kt:218-223). `Av1DDFrameProjection` reads its sequence span and mutates nothing (Av1DDFrameProjection.kt:191-228). Identity of packets is `Av1DDPacket` fields (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt:109-112).

## Behavior notes

1. Immutable identity fields: `ssrc`, `timestamp`, `frameNumber`, `index` (frame number plus cycles), `templateId`, `activeDecodeTargets`, `rawDependencyDescriptor`. Mutable: sequence span, seen flags, `structure`, `frameInfo`, `isKeyframe`, `projection`, `isAccepted` (Av1DDFrame.kt:29-168).
2. The packet constructor seeds the span from one packet; `rawDependencyDescriptor` is cloned from the packet's DD header extension only when `frameInfo` could not be parsed, so a later structure can re-parse it (Av1DDFrame.kt:175-195).
3. An `init` assert checks `(index and 0xffff) == frameNumber`, binding the unwrapped index to the 16-bit frame number (Av1DDFrame.kt:170-173).
4. `addPacket` requires `matchesFrame(packet)`, widens the sequence span in both directions with serial arithmetic, ORs the start/end/marker flags, and fills in `structure`/`frameInfo` if they were still null (Av1DDFrame.kt:197-230).
5. `addPacket` assumes every packet arrives exactly once; the class doc names `PaddingTermination` (duplicate filter) as a precondition (Av1DDFrame.kt:198-203).
6. `updateParse` re-runs `Av1DependencyDescriptorReader` over the stored raw descriptor with a structure learned later; parse failure keeps the old state and logs (Av1DDFrame.kt:232-250; rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt).
7. `matchesFrame(pkt)` is ssrc, timestamp, and frame number equality (Av1DDFrame.kt:272-273). `matchesSSRC` compares ssrc only (Av1DDFrame.kt:263).
8. `validateConsistency` throws a descriptive `RuntimeException` when a packet's `frameInfo` differs from the frame's; the frame map catches and logs it (Av1DDFrame.kt:275-293; Av1DDFrameMap.kt:88-92).
9. `isImmediatelyAfter` is frame-number adjacency modulo 2^16 (Av1DDFrame.kt:294-295).

## Rust design

`struct Av1DdFrame` with plain fields; `Option<FrameInfo>`, `Option<Arc<Av1TemplateDependencyStructure>>`, `Option<Av1DdFrameProjection>` (or a projection id plus a side table). It lives inside the frame map owned by the projection context, which is owned by one endpoint's ordered task (R-mx-006), so the Kotlin `@Synchronized` discipline around frames (Av1DDFrameProjection.kt:196-227) disappears: the owning task is the only accessor. `addPacket` becomes `fn add_packet(&mut self, pkt: &Av1DdPacket)`. Keep fact 5's precondition as a `debug_assert` plus the `require` from the map. `updateParse` takes the reader output; port the rtp-module reader first. The raw-descriptor copy (fact 2) stays a small owned byte buffer, because the packet buffer is pooled and will be reused.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — one frame struct per new frame (per frame, not per packet), plus one raw-descriptor clone only for frames whose first packet lacked a parse (fact 2); copies — that clone only; locks — upstream synchronizes frame access in the projection; the port drops it via task ownership; syscalls — none; at 10x — frames are bounded by the 500-entry map per SSRC, so memory is bounded; nothing breaks first.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store frames by value in a fixed ring (no heap per frame) inside the frame map | Removes one heap allocation per frame on the video path | low | Checklist item 1: frames are fixed-shape, short-lived records; pool discipline (docs/10#2 S1) makes the count zero after map construction |

## Tests and fixtures

Port `Av1DDAdaptiveSourceProjectionTest.kt`; it exercises frame accumulation, late structure parsing, and the sequence-span logic through the real context. No separate fixture beyond the AV1 DD packets that test builds with its `ScalableAv1PacketGenerator` (same generator as the Av1DDPacket record's tests).

## Open questions

none
