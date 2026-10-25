---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java
lang: java
loc: 467
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, RTCP]
rust_crates: [bytes, tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java", "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp9/Vp9Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
---
## Purpose

One instance projects one source to one receiver: it filters that source's packets to the currently chosen quality and hides every switch from the receiver. It owns a single codec context, replaces it when the packet stream demands it, and hands the egress RTP state across each replacement (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java:37-53). This is the "one per source, per receiver" rewriter of docs/02-media-plane.md#4.4 row 1.

## In the system

`PacketHandler.lookupOrCreateAdaptiveSourceProjection` constructs one per `MediaSourceDesc`, keyed by every encoding SSRC of the source, and wires the keyframe callback to the `keyframeNeeded` event with the endpoint id and the source's primary SSRC (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:142-168). `BitrateController` forwards `accept`/`transformRtp`/`transformRtcp` to the handler and pushes new target indexes via `allocationChanged` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:90, 144-156, 309; PacketHandler.kt:190-200). The keyframe event reaches the sender-side `KeyframeRequester` through the endpoint, where rate limits and the keyframe budget apply (docs/02-media-plane.md#4.4 row 6). `targetSsrc` is the source's primary SSRC (low simulcast layer) and is what SRs must match to pass (AdaptiveSourceProjection.java:63-67; PacketHandler.kt:122-131). Upstream claims thread safety (AdaptiveSourceProjection.java:50), but `getContext` explicitly assumes no concurrent access (AdaptiveSourceProjection.java:240-242).

## Behavior notes

1. Construction stores only `targetSsrc`, the diagnostic context, the logger, and the keyframe callback. `targetIndex` starts at `RtpLayerDesc.SUSPENDED_INDEX` (-1); the context starts null because the payload type is unknown until first arrival (AdaptiveSourceProjection.java:91-97, 105-120, 71-86).
2. `accept(packetInfo)`: get-or-create the context, drop suspended-encoding packets with a warning, snapshot `targetIndex`, delegate acceptance to the context (AdaptiveSourceProjection.java:159-181).
3. Keyframe requests are checked on every packet, accepted or not, because the bridge may be forwarding low quality while wanting high quality. The request fires only when the context needs a keyframe AND the target index is above SUSPENDED: a suspended target forwards nothing, so no stale layer needs fixing (AdaptiveSourceProjection.java:183-199).
4. Keyframe-wait metrics: four volatile counters track how long the projection keeps needing a keyframe while not suspended — current-since, total, max, and completed count — plus two `VideobridgeMetrics` increments on completion. Reads/writes are deliberately unsynchronized; upstream calls the races benign because this is instrumentation only (AdaptiveSourceProjection.java:135-150, 204-232).
5. `getContext` selects by packet class: `Vp8Packet` with temporal-layer index and picture ID -> VP8 context (VP8 simulcast/SVC); `Vp8Packet` without either -> generic context keyed to the payload type; `Vp9Packet` -> VP9 context; `Av1DDPacket` -> AV1-DD context; anything else -> generic context keyed to payload type (AdaptiveSourceProjection.java:248-343).
6. A VP8 context switch treats "simulcast off" as a codec change: the same file reuses the generic context when the payload stops being scalable, and rebuilds the generic context whenever the payload type changes (AdaptiveSourceProjection.java:253-297, 330-342).
7. Every switch first snapshots the old context's `RtpState` (or the seed `(targetSsrc, 1, 1)` when no context exists) and passes it to the new context's constructor, preserving seq/timestamp continuity (AdaptiveSourceProjection.java:269-274, 348-364).
8. Persistent state is saved before every `getRtpState` handover. Only the AV1-DD context produces any; a non-AV1 state is logged as unexpected. A null state removes the saved entry (AdaptiveSourceProjection.java:366-386).
9. `rewriteRtp` delegates to the current context and propagates `RewriteException`; a null context is a silent no-op (AdaptiveSourceProjection.java:393-401).
10. `rewriteRtcp` accepts the SR untouched when no context exists; otherwise the context decides (AdaptiveSourceProjection.java:409-418).
11. `getDebugState` emits targetSsrc, needsKeyframe, targetIndex, the four keyframe-wait counters, and (in FULL mode) the context's debug state (AdaptiveSourceProjection.java:432-466).

## Rust design

`struct SourceProjection` in `bridge::cc`, owned by the per-receiver packet handler inside the endpoint task. Fields: `target_ssrc: u32`, `context: Option<ContextEnum>`, `target_index: i32`, `persistent_states: Option<Av1PersistentState>` (single slot, not a class-keyed map — fact 8 shows only AV1 participates), and the keyframe-wait counters behind plain fields (single-owner) plus exported metrics.

`ContextEnum` is an enum (`Generic(GenericProjectionContext) | Vp8(Vp8Context) | Vp9(Vp9Context) | Av1DD(Av1DDContext)`). This replaces the Java `instanceof` chain of `getContext` with a match on the parsed packet kind plus the payload-type check for the generic case, which is the same decision table with the same outcomes. Packet-kind detection itself stays upstream of this struct: the receive pipeline already tags packets as Vp8/Vp9/Av1DD during parsing (docs/02-media-plane.md#4.1).

Keep fact 3's gating exactly: `needs_keyframe && target_index > SUSPENDED_INDEX` triggers one `keyframe_needed(endpoint, ssrc)` message per accepted-or-rejected packet while the condition holds. Rate limiting stays in `KeyframeRequester`, not here (docs/10#4 M5).

The keyframe-wait metrics become `metrics` crate counters updated inline; drop the volatile/unsynchronized subtlety by construction (single owner). Debug state serializes with `serde` only when requested.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): steady-state allocations per packet are zero (a context-local accept plus arithmetic); no data copies (rewrites are in-place per the context records); the class-keyed `HashMap` is touched only on context switches, not per packet; no syscalls; at 10x scale per-endpoint state is a handful of structs times sources received, bounded by LastN.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Enum dispatch instead of `instanceof` + virtual calls in `getContext`/`accept` | Removes a class-cast chain and a virtual dispatch per packet; branch-predictable | low | Checklist item 1/2: the decision is a closed set of four variants known from the parsed packet kind (docs/10#2 S4 adjacent; zero-copy discipline) |
| Single persistent-state slot instead of `HashMap<Class, Object>` | Removes map machinery from context switches; one `Option` field | low | Upstream data shows at most one producer class (fact 8); a map is unearned generality (docs/10#5 item 1) |

## Tests and fixtures

Port `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java` (drives the context-switch matrix through this class) and `jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt` (drives accept/transform from the allocator side). Required fixtures under `rtp/`: VP8 packets with and without temporal-layer/picture-ID fields (to prove facts 5-6 both ways) and a VP8 keyframe after suspension (fact 3-4 gating). Add a Rust unit test for the keyframe-wait counter transitions, which upstream does not cover directly.

## Open questions

1. Fact 3 fires `keyframeRequester.run()` per packet while the need persists. Confirm the upstream event path coalesces these (KeyframeRequester rate limits per docs/02#4.4 row 6) so the Rust port does not add a second, different limiter here. resolved: the KeyframeRequester IS the limiter — every request passes through the per-receiver and per-source `RateLimit` checks inside `requestKeyframe` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:203-240; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.md, corpus complete), so per-packet `run()` calls are throttled there and the Rust port must not add a second limiter at the projection.
2. The VP9 and AV1-DD context constructors take the same `RtpState` handover. Whether their persistent-state surfaces match fact 8. resolved: see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.md and .../cc/av1/Av1DDAdaptiveSourceProjectionContext.md (corpus complete) — both records document their RtpState-seeded persistent state; any surface mismatch is recorded there, not here.
