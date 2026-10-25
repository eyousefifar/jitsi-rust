---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt
lang: kt
loc: 694
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-006, R-mx-007]
touchpoints: [RTP, RTCP, AV1 dependency descriptor]
rust_crates: [bytes, tracing]
perf_items: 3
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrame.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/Av1DependencyDescriptorHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
---
## Purpose

The AV1 dependency-descriptor implementation of `AdaptiveSourceProjectionContext`. Per packet it places the packet in the per-SSRC frame map, asks the quality filter for an accept decision on new frames, creates a per-frame projection that keeps the receiver-visible stream continuous across encoding switches, DT switches, resumptions, and resets, and rewrites accepted packets and sender reports. It is the AV1 sibling of `VP8AdaptiveSourceProjectionContext` and `Vp9AdaptiveSourceProjectionContext`, and the main carrier of R-mx-007 for AV1.

## In the system

`AdaptiveSourceProjection.getContext` creates it when an `Av1DDPacket` arrives and no AV1 context is active, seeding from the accumulated `RtpState` and a per-class `persistentStates` entry that survives switches to other codec contexts (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java:313-328, 363-385). `PacketHandler`/`BitrateController` call `accept(packetInfo, targetIndex)` and then `rewriteRtp` for accepted packets (jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt). It implements the `AdaptiveSourceProjectionContext` contract: accept, needsKeyframe, rewriteRtp, rewriteRtcp, getRtpState, getPersistentState, getDebugState (jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java:37-99). The inbound `Av1DDPacket` is produced by the receive pipeline's `Av1DDParser` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:48-69). docs/02-media-plane.md#4.4 lists the projection invariants this file implements.

## Behavior notes

### accept path

1. Non-AV1 packets are refused with a warning; a packet too old for the frame map (insertion returns null) is dropped (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:81-92).
2. On a new frame that is a keyframe of a not-currently-projected SSRC, `haveSubsequentNonAcceptedChain` may demote the frame to non-keyframe: if a later frame in the map already broke the chain protecting the target decode target, switching on at this keyframe would strand the decoder (Av1DDAdaptiveSourceProjectionContext.kt:96-107, 187-219).
3. `partOfActiveChain` is true only when, for every decode target protected by the given chain, the frame's DTI is neither NOT_PRESENT nor DISCARDABLE (Av1DDAdaptiveSourceProjectionContext.kt:207-219).
4. A frame is accepted only when the quality filter accepts it and `frameIsProjectable` holds (new SSRC, or frame index at or after `lastFrameNumberIndexResumption`); acceptance creates a projection, and a projection failure reverts `isAccepted` and drops (Av1DDAdaptiveSourceProjectionContext.kt:108-134, 253-257).
5. Per packet, accept requires the frame's projection to accept it; three warn branches explain closed-projection, missing-projection, and open-but-refused cases (Av1DDAdaptiveSourceProjectionContext.kt:137-151).
6. A projection becomes `lastAv1FrameProjection` when its earliest projected sequence number is newer than the previous latest (Av1DDAdaptiveSourceProjectionContext.kt:131-133).

### projection creation (four paths)

7. `createProjection` dispatches: new SSRC -> encoding switch; frame-map reset -> reset; filter-reported resumption -> resumption; else in-encoding (Av1DDAdaptiveSourceProjectionContext.kt:284-302).
8. Encoding switch requires a keyframe start packet; it sets `lastFrameNumberIndexResumption`, leaves a one-packet sequence gap (two when the previous projected frame never saw its end, and closes that old projection so the gap is never filled), projects a timestamp from wall-clock elapsed 33 ms units (minimum one, fallback 3000 = 90 kHz / 30), increments the projected frame number by one when a next template id exists (else keeps the incoming one), and computes `templateIdDelta` from `getTemplateIdDelta(nextTemplateId, structure.templateIdOffset)` (Av1DDAdaptiveSourceProjectionContext.kt:304-373).
9. Resumption re-bases on the previous frame in the map: timestamp delta of the last projection is replayed, frame number increments by one, sequence numbers continue from the last projected with a gap matching the distance from the last frame's latest known sequence, and the template structure is rewritten to follow the pre-resumption structure when present (Av1DDAdaptiveSourceProjectionContext.kt:375-439).
10. Reset applies the last projection's seq/timestamp/frame-number deltas linearly onto the incoming frame after a large stream jump, again chaining template ids when a structure is present (Av1DDAdaptiveSourceProjectionContext.kt:441-501).
11. In-encoding projection picks a reference accepted frame (previous, else next, else the last projected frame), then walks frame-by-frame to the target frame accumulating `seqGap`, which collapses gaps of consecutive unprojected frames and accounts for unseen start/end packets (Av1DDAdaptiveSourceProjectionContext.kt:503-603; seqGap at 221-252). `templateIdDelta` is inherited from the last projection (Av1DDAdaptiveSourceProjectionContext.kt:598).
12. When a DT changed or the frame carries `activeDecodeTargets`, the projection gets a `dti` bitmask = the structure's DT bitmask for the current DT, which the rewrite then installs as `activeDecodeTargetsBitmask` (Av1DDAdaptiveSourceProjectionContext.kt:121, 369, 435, 497, 599; Av1DDFrameProjection.kt:167-174).

### rewrite and state handoff

13. `needsKeyframe` is the filter's flag or "no frame projected yet" (Av1DDAdaptiveSourceProjectionContext.kt:605-611).
14. `rewriteRtp` throws `RewriteException` for non-AV1 packets, frames aged out of the map, or frames without a projection; otherwise delegates to the projection (Av1DDAdaptiveSourceProjectionContext.kt:613-629).
15. `rewriteRtcp` rewrites a sender report only when its SSRC matches the last projected frame; it rewrites sender SSRC and shifts the RTP timestamp by the last projection's timestamp delta, returning false (drop) otherwise (Av1DDAdaptiveSourceProjectionContext.kt:631-652).
16. `getRtpState` exports the last projection's ssrc, latest projected sequence number, and timestamp for the next context; `getPersistentState` exports `(frameNumber, nextTemplateId ?: 0)` as `Av1PersistentState` so a later AV1 context resumes numbering (Av1DDAdaptiveSourceProjectionContext.kt:654-663, 691-694; AdaptiveSourceProjection.java:363-385).
17. `prevFrame`/`nextFrame` are `@Synchronized`; all other state is single-threaded by construction (Av1DDAdaptiveSourceProjectionContext.kt:262-269).

## Rust design

`struct Av1DdProjectionContext` owning `HashMap<u32, Av1DdFrameMap>`, `Av1DdQualityFilter`, `last_projection: Av1DdFrameProjection` plus its frame identity (map key + index), and `last_frame_number_index_resumption: i64`. Seeding: build the frame-less projection from `RtpState` + `Av1PersistentState` exactly as upstream (fact 16; the secondary constructor of Av1DDFrameProjection.kt:95-113). The context lives inside the endpoint's ordered task (R-mx-006), so facts 17's monitors and the map synchronization vanish. Errors: `rewriteRtp` returns `RewriteError` variants (WrongCodec, FrameAgedOff, NoProjection) instead of exceptions. The `checkNotNull` walks in the in-encoding path become `Option` handling that falls back to the last projected frame — never a panic on the packet path. Keep the four creation paths as four private functions returning the same projection struct; the decision tree is wire-visible and must not be reordered. Timestamp/seq arithmetic uses the shared `rtp_utils` module (serial-number helpers shared with `ResumableStreamRewriter`). Trace time-series points compile only under the `tracing` max-level feature.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — one `Av1DDFrame` per new frame, one `Av1DDFrameProjection` per accepted frame, one map entry per SSRC; copies — none beyond the frame's raw-descriptor copy; locks — monitors on frame-map navigation (fact 17) and inside the maps; syscalls — none; at 10x — the first cost is the in-encoding walk (fact 11): one step per frame between the reference and the target, up to the 500-frame map window, per accepted frame.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop all `@Synchronized` (context, maps, frames) via single-task ownership | One-to-three monitor acquires per packet removed on the video path | low | Checklist item 3: every caller runs in the endpoint's ordered task (R-mx-006); locks defend against nothing (docs/10#2 S3) |
| Cache a cumulative projected-sequence gap per frame to shorten the in-encoding walk to O(1) | Removes up-to-500-step walks after long unaccepted runs | medium | Checklist item 5: the walk is the only super-constant term; the cache reproduces the same sums (seqGap is additive over the walk), so wire output is unchanged, but the invariant needs a property test |
| Gate time-series point construction behind a lazy trace macro (upstream already checks `isTraceEnabled`, Av1DDAdaptiveSourceProjectionContext.kt:153) | Zero cost when tracing off | low | Checklist item 1: per-packet logging structs must not allocate when disabled |

## Tests and fixtures

Port `Av1DDAdaptiveSourceProjectionTest.kt` wholesale: it drives single-packet projection, simulcast switching, resumption, reset, DT switching, SR rewriting, and persistent-state round trips through the real context with a scalable AV1 packet generator. Risk: high — the R-mx-007 continuity rules are the review gate. Fixtures under `rtp/`: an AV1 DD keyframe with template dependency structure, a later frame of the same encoding, a second-encoding keyframe (simulcast switch), and a sender report; these replay through the context and byte-compare the rewritten output.

## Open questions

1. The wall-clock timestamp heuristic on encoding switch (fact 8: 3000 ticks per 33 ms unit, minimum 1) trades timestamp accuracy for simplicity; upstream tests accept the resulting values, so the port must reproduce the same arithmetic. resolved: no consumer needs tighter accuracy — the bridge never originates SRs for forwarded streams: `RtcpSrUpdater` only patches packet/octet counts and drops SRs for SSRCs with no sent RTP, leaving sender-info timestamps untouched (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt:28-41), so projected RTP timestamps are consumed only by receivers' jitter buffers.
2. Whether `haveSubsequentNonAcceptedChain` (fact 2) can scan frames whose `frameInfo` is null and needs `updateParse`. resolved: yes, verified — the `nextFrameWith` predicate calls `it.updateParse(structure, logger)` whenever `it.frameInfo == null` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt:186-206), so the Rust port's query must hold `&mut` access to the frame map or use interior mutability for the lazy re-parse.
