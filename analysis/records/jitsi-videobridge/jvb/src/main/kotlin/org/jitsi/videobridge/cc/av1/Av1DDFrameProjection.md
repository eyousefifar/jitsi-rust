---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt
lang: kt
loc: 246
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, AV1 dependency descriptor]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
---
## Purpose

The per-frame rewrite plan for one projected AV1 frame: a target SSRC, one timestamp, a sequence-number delta, a frame number, a template-id delta, an optional decode-target bitmask, and a marker decision. `rewriteRtp` applies it to packets in place. This is where R-mx-007's "switch is transparent to the receiver" rule becomes byte edits.

## In the system

`Av1DDAdaptiveSourceProjectionContext` builds one per accepted frame via the four `create*Projection` paths, keeps the latest as `lastAv1FrameProjection`, and seeds a placeholder from `RtpState` plus `Av1PersistentState` when the context starts (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:65-72, 113-134, 284-603). The context's `accept` consults `projection.accept` per packet and `rewriteRtp` delegates to `projection.rewriteRtp` (Av1DDAdaptiveSourceProjectionContext.kt:137-151, 613-629). Template-id arithmetic (`applyTemplateIdDelta`, mod 64) comes from the packet module (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt:222-231).

## Behavior notes

1. Fields are fixed at construction; only `closedSeq` mutates later. -1 means "open" (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt:33-84).
2. The secondary constructor seeds a frame-less projection from handoff state: `av1Frame = null`, `frameNumber ?: 0`, `templateIdDelta = templateId ?: -1`, and the "sequenceNumberDelta" argument is then the absolute latest sequence number, returned as-is by the seq getters (Av1DDFrameProjection.kt:87-113, 205-219).
3. `rewriteRtp` writes ssrc, timestamp, and rewritten sequence number in place; `mark` only sets the marker bit on the last packet of the frame and never clears one (Av1DDFrameProjection.kt:124-151).
4. The dependency descriptor is rewritten only when the projected frame number or template id differs, or a `dti` bitmask is set; unchanged frames skip the re-encode entirely (Av1DDFrameProjection.kt:153-158).
5. Before rewriting, a `check` requires any `newTemplateDependencyStructure` to be the same object as the active structure (identity, not equality) (Av1DDFrameProjection.kt:160-165).
6. `structure.templateIdOffset` is shifted by `templateIdDelta`; then, when `dti` is set, `activeDecodeTargetsBitmask = dti` unless the packet carries a new structure and `dti` equals the all-targets bitmask (Av1DDFrameProjection.kt:167-174).
7. The packet's DD header extension is re-encoded into the packet buffer after the descriptor edits (`reencodeDdExt`) (Av1DDFrameProjection.kt:176-178; Av1DDPacket.kt:145-154).
8. `accept` requires the packet to belong to the frame and, once closed, only sequence numbers strictly older than `closedSeq` pass (Av1DDFrameProjection.kt:191-203).
9. `close()` freezes `closedSeq` at the frame's latest known sequence number; the context calls it when switching encodings away from an incomplete frame (Av1DDFrameProjection.kt:224-228; Av1DDAdaptiveSourceProjectionContext.kt:321-331).
10. `getNextTemplateId` returns `templateIdDelta` for a frame-less seeded projection, else rewrites `structure.templateIdOffset + templateCount`; the context uses it to chain template ids across switches and for `Av1PersistentState` (Av1DDFrameProjection.kt:233-238; Av1DDAdaptiveSourceProjectionContext.kt:347-359, 660-663).
11. Access to `closedSeq` and the seq getters synchronizes on the frame object (Av1DDFrameProjection.kt:196-227).

## Rust design

`struct Av1DdFrameProjection` with plain fields; `av1_frame: Option<NonNull>` is replaced by storing the frame's index in the owning map and re-borrowing, or by the context holding `(frame_index, projection)` together — projections are always used with their frame inside one task. `rewrite_seq_no`/`rewrite_template_id` are `u16`/`u8` modular helpers; template ids are mod 64 (fact 10, Av1DDPacket.kt:222-231). `rewriteRtp` edits the pooled packet buffer in place (docs/10 S4): ssrc, timestamp, seq, then optionally the DD extension re-encode. The identity `check` of fact 5 becomes an `Arc::ptr_eq` on `Option<Arc<Av1TemplateDependencyStructure>>`. `closed_seq: Option<u16>` replaces the -1 sentinel. Errors: fact 5's `check` becomes a returned `RewriteError`; it must not silently pass, or the re-encoded descriptor would disagree with the structure. No async, no I/O.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — none per packet (one projection struct per accepted frame); copies — one DD-extension re-encode into the same packet buffer, only when the descriptor actually changes (fact 4); locks — monitor on the frame per accept and per getter (fact 11); syscalls — none; at 10x — nothing grows; the re-encode is bounded by descriptor size.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Frame-lock removal via single-task ownership of frame plus projection | Removes one monitor acquire per accepted packet and per seq getter | low | Checklist item 3: accept and rewrite run in the endpoint's ordered task (R-mx-006); the lock defends against nothing (docs/10#2 S3) |

## Tests and fixtures

Port `Av1DDAdaptiveSourceProjectionTest.kt`; it asserts projected seq/timestamp/frame number/template id continuity across simulcast switches and resumptions — exactly facts 3, 4, 6, and 10. Byte-level assertion of the re-encoded DD extension (fact 7) is covered by the same test's packet re-parsing.

## Open questions

1. Whether any client sends a DD extension whose re-encoded length differs from the original (forcing the remove-plus-add path in `reencodeDdExt`, Av1DDPacket.kt:151-154) — affects buffer headroom needs in the Rust port. blocked: needs a capture of Chrome AV1 SVC traffic; no capture exists under analysis/fixtures/.
