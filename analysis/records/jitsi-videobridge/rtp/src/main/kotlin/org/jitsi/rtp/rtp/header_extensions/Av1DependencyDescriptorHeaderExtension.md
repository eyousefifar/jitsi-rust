---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt
lang: kt
loc: 936
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: [bytes]
perf_items: 3
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt", "rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/DumpAv1DependencyDescriptor.kt"]
fixtures_needed: ["rtp/", "av1/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
---

Deep bitstream detail lives in [Av1DependencyDescriptorHeaderExtension-notes.md](Av1DependencyDescriptorHeaderExtension-notes.md) next to this record. This record holds the system view; the sidecar holds the field-by-field codec tables.

## Purpose

The complete AV1 dependency descriptor (DD) RTP header-extension codec: the bitstream reader (`Av1DependencyDescriptorReader`), the writer (`Av1DependencyDescriptorHeaderExtension.write`), the stream-scoped template dependency structure (`Av1TemplateDependencyStructure`), and the frame-info/decode-target model (`FrameInfo`, `DTI`, `Resolution`). It implements the AV1 RTP spec appendix. This is the wire codec; consumers keep the parsed model.

## In the system

`Av1DDPacket` is the pipeline consumer: its constructor parses via `Av1DependencyDescriptorReader.parse(structure)` with the SSRC's current structure from `Av1DDParser`, falls back to `parseStateless` on failure, and exposes `isKeyframe` as "carries a new template dependency structure" (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt:57-94). The consumer-side history and layer-graph rebuild are the wave-5 record [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]. The projection side re-encodes: `Av1DDFrameProjection` mutates `frameNumber`, `frameDependencyTemplateId`, `structure.templateIdOffset`, and `activeDecodeTargetsBitmask` on the parsed descriptor and calls `reencodeDdExt`, which rewrites the extension bytes in the packet (templateIdOffset write at Av1DDFrameProjection.kt:167; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt:153-176; Av1DDPacket.kt:144-157). `Av1DDAdaptiveSourceProjectionContext` reads `frameInfo` DTIs for accept/drop decisions and uses `getDtBitmaskForDt` when retargeting decode targets (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:209-214, 369).

## Behavior notes

1. Mandatory fields are 24 bits: startOfFrame(1), endOfFrame(1), frameDependencyTemplateId(6), frameNumber(16). They parse statelessly, without any structure (Av1DependencyDescriptorHeaderExtension.kt:568-591, 622-627).
2. A 3-byte descriptor means "no optional fields". Anything longer starts with 5 flag bits: templateDependencyStructurePresent, activeDecodeTargetsPresent, customDtis, customFdiffs, customChains (Av1DependencyDescriptorHeaderExtension.kt:184-200, 629-634).
3. `parse` requires an external structure when the packet carries none, and throws `Av1DependencyException("No external dependency structure specified for non-first packet")` otherwise (Av1DependencyDescriptorHeaderExtension.kt:595-618, 640-643).
4. `frameInfo` resolves lazily: template index = (templateId + 64 - templateIdOffset) mod 64; an index outside the structure's template count throws `Av1DependencyException("Invalid template ID ... Missed a keyframe?")` (Av1DependencyDescriptorHeaderExtension.kt:72-91). Custom DTIs/fdiffs/chains on the packet override the template's values (lines 87-89).
5. When activeDecodeTargets is absent but the packet carries a new structure, the reader defaults the mask to all decode targets (Av1DependencyDescriptorHeaderExtension.kt:645-649). The writer mirrors this: it omits the mask when it equals the all-ones value of the carried structure (lines 110-117, 186-190).
6. Template dependency structure wire order: templateIdOffset(6), decodeTargetCount-1(5), template layers (differential 2-bit codes, terminator 3), DTIs (2 bits x templates x targets), template FDiffs (follow-bit + 4-bit fdiff-1 chains), chains (ns(dtCount+1) count, ns per-target protection, 4-bit deltas), optional render resolutions (16+16 bit w/h minus 1) (Av1DependencyDescriptorHeaderExtension.kt:373-458, 682-711). The ns() non-symmetric integer codec is shared with the AV1 bitstream spec (util/BitReader.kt:101-115; Av1DependencyDescriptorHeaderExtension.kt:526-538).
7. Frame FDiffs use a different, size-prefix form: 2-bit selector (4/8/12 bits) + value-1, terminated by selector 0; values above 0x1000 throw (Av1DependencyDescriptorHeaderExtension.kt:233-240, 291-296, 772-779). Template FDiffs are always 4-bit with a follow bit. This asymmetry is spec, not a bug.
8. `Av1TemplateDependencyStructure.clone` shares its lists by reference and copies only scalars, on the stated assumption that lists never mutate; `templateIdOffset` is a `var` and IS mutated by projection rewrite (Av1DependencyDescriptorHeaderExtension.kt:362-371; Av1DDFrameProjection.kt:163).
9. `canSwitchWithoutKeyframe(fromDt, toDt)` scans templates for one with inter-picture dependency whose DTI for fromDt is present and for toDt is SWITCH (Av1DependencyDescriptorHeaderExtension.kt:460-467). `getDtBitmaskForDt(dt)` starts all-ones and clears targets whose frames appear without dt (lines 469-482). `hasInterPictureDependency` means some fdiff > spatialId (lines 872-876).
10. Construction validates structure consistency: uniform chain counts, temporal/spatial ids within maxima, render-resolution count == maxSpatialId+1 (Av1DependencyDescriptorHeaderExtension.kt:322-335). `DTI.fromInt` throws on any 2-bit value outside 0..3 (lines 919-922).
11. `toString`/`toJson` build Jackson `ObjectMapper`s per call, for logging only (lines 252-288, 484-523, 861-870).

## Rust design

Types: `struct Av1Dd { mandatory fields, new_structure: Option<Av1TemplateStructure>, active_decode_targets: Option<u32>, dtis/fdiffs/chains: Option<Vec<_>>, structure: Arc<Av1TemplateStructure> }`. `Av1TemplateStructure` is immutable after construction except `template_id_offset` (fact 8): make it `Arc<Structure>` with the offset in a `Cell`-free interior or store the rewritten offset per-packet on the descriptor instead — prefer the latter, it removes shared mutation. Reader/writer port as `Av1DdReader::parse(bits: &mut BitReader, dep: Option<&Arc<Structure>>) -> Result<Av1Dd, Av1DdError>` and `write(&self, buf: &mut [u8]) -> Result<(), Av1DdError>`; `parse_stateless` for the keyframe-detection path. Port `BitReader`/`BitWriter` first; both have upstream tests and their own worklist records. Errors: one `Av1DdError` enum replacing `Av1DependencyException`; consumers log-and-degrade exactly as Av1DDPacket.kt:69-87. Jackson logging (fact 11) becomes `tracing` fields; never serialize when disabled. The bit-level layout must be a byte-exact port; docs/07-rust-port-architecture.md#3.3.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: parse allocates the model (templates x targets lists) once per keyframe plus shallow per-packet `FrameInfo` resolution; `frameInfo` is lazy so 3-byte descriptors never build it (fact 4). Writer allocates nothing beyond the buffer.
2. Copies: parse copies structure lists into `Av1TemplateDependencyStructure` (fact 6); the consumer clones the structure per keyframe history insert (Av1DDParser record). `Arc` sharing removes deep clones, as that record already accepted.
3. Locks: none in this file. 4. Syscalls: none.
5. At 10x scale: per-packet cost is the 24-bit mandatory read plus a map lookup; keyframe bursts pay structure parse. Jackson `toString` per packet would dominate if always-on; upstream calls it only under trace logging (Av1DDParser.kt:71-97).
6. Techniques: S1/S4 do not apply (no buffer pooling here); the win is allocation shape.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Arc`-shared immutable structure; per-packet parse borrows it | Removes list deep-copies on parse and clone; one allocation per keyframe instead of per packet | low | Structures are read-only between keyframes (fact 8); shared immutability is the exact `Arc` use case (docs/10#5 item 1-2) |
| Lazy `frameInfo` retained (not eager) | 3-byte descriptors (majority after keyframe) skip template resolution | low | Upstream already defers it (fact 4); eager resolution would spend work on every packet for nothing |
| Struct-of-arrays or `SmallVec` for template DTI/FDiff tables | Template lists are fixed-shape and small (<= 64 templates); avoids per-template Vec churn | medium | Parse happens once per keyframe but at scale (many SSRCs); docs/10#5 item 5 |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtensionTest.kt` wholesale (reader/writer round-trips, structure parse, frameInfo, exception paths) and keep `DumpAv1DependencyDescriptor.kt` as a debug utility. Fixtures: `av1/` needs captured DD bytes for at least L1T2, L2T2 (simulcast-style), and one full-chain SVC structure; `rtp/` packets carrying them. Required because risk is high (docs/11#3.1 rule 4). The Av1DDPacketTest and Av1DDAdaptiveSourceProjectionTest named in the consumer records gate the semantics end to end.

## Open questions

- The writer's `check(length == 3)` for descriptors without optional fields (fact 2 context, Av1DependencyDescriptorHeaderExtension.kt:171-174) means the pipeline must never pre-allocate a longer ext slot for such packets. Confirm no projection path allocates a fixed-size slot; resolve by tracing `reencodeDdExt` sizing at port time (Av1DDPacket.kt:151-155 resizes to `encodedLength`).
