---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt
lang: kt
loc: 203
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, RTCP]
rust_crates: [tracing]
perf_items: 2
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
---

## Purpose

`PacketHandler` applies a `BandwidthAllocation` to the packet stream. It owns one `AdaptiveSourceProjection` per forwarded media source, keyed by every SSRC of every encoding, and routes RTP accept/rewrite and RTCP SR rewrite through them. It converts layer decisions into forwarded packets.

## In the system

Owned by `BitrateController` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:90). `Endpoint.preProcess` calls `transformRtp` in the transceiver's send pre-processor and `transformRtcp` for SRs (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:325-360); `Endpoint.accept` calls `accept` per forwarded video packet (Endpoint.kt:1011-1018). Allocation changes arrive from the controller's event handler (BitrateController.kt:305-321). The projections implement the R-mx-007 rewriting rules (AdaptiveSourceProjection.java).

## Behavior notes

1. Projections are keyed by SSRC in a `ConcurrentHashMap`; creation is guarded by `synchronized` on the map (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:65-70, 148-171).
2. `transformRtp` records `firstMedia` on the first packet, looks up the projection by SSRC, rewrites in place, and returns false for an unknown SSRC or a `RewriteException` (PacketHandler.kt:73-100). The endpoint then drops the packet with a warning (Endpoint.kt:340-344).
3. A debug build asserts `rewriteRtp` never modifies the VP8 payload (PacketHandler.kt:88-94).
4. `accept(packetInfo)` drops packets with unknown SSRCs and counts them (PacketHandler.kt:105-114).
5. `accept(rtcpSrPacket)`: SRs for unmanaged SSRCs pass (audio or not forwarded; stripped later in `RtcpSrUpdater`); managed SRs pass only when their sender SSRC equals the projection's target SSRC (PacketHandler.kt:122-130).
6. `transformRtcp` rewrites the SR through the projection, false when unmanaged (PacketHandler.kt:135-136).
7. Projection creation requires a media source with at least one `RtpEncodingDesc`; every encoding's primary SSRC maps to the same projection (PacketHandler.kt:142-171). The keyframe callback fires `keyframeNeeded(endpointId, primarySSRC)` through the controller's event emitter (PacketHandler.kt:155-162; BitrateController.kt:297).
8. `allocationChanged`: an empty allocation suspends every projection (`SUSPENDED_INDEX`); otherwise each source's target layer index (or -1) is pushed into its projection (PacketHandler.kt:190-202).
9. `timeSinceFirstMedia` feeds the trust-BWE gate (PacketHandler.kt:173; BitrateController.kt:117-119).

## Rust design

`PacketHandler` struct owned by the endpoint task. `HashMap<u32, usize>` maps every encoding SSRC to an index into a `Vec<AdaptiveSourceProjection>`; the ConcurrentHashMap plus synchronized creation (facts 1, 7) collapses to single-task ownership (R-mx-006) — the upstream concurrency exists only because allocation ran on shared pools while packets ran on the endpoint queue. Methods are `fn accept(&mut self, &mut PacketInfo) -> bool`, `transform_rtp`, `accept_sr`, `transform_sr`, `allocation_changed(&BandwidthAllocation)`. The keyframe callback becomes a channel message or direct call into the conference actor, preserving fact 7's trigger. `RewriteException` maps to a typed error; a failed rewrite drops the packet exactly as fact 2. Projections themselves are ported under the AdaptiveSourceProjection record.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): every forwarded video packet does one hash lookup and one delegate call (facts 2, 4). SR handling is per-SR. Zero copies are made here — `rewriteRtp` edits in place (fact 2).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-task ownership removes the `ConcurrentHashMap` and its lock on creation | One lock-free lookup per packet; no sync map overhead | low | Checklist item 3: per-packet map access does not need cross-thread visibility when R-mx-006 orders the path |
| `numDroppedPacketsUnknownSsrc` as a plain counter; no AtomicInteger | Removes one atomic RMW per unknown-SSRC drop | low | Checklist item 3: same single-writer argument |

## Tests and fixtures

Covered through `BitrateControllerTest`, which drives accepts, transforms, keyframe requests, and unknown-SSRC drops end to end. No wire fixture needed here; projection-level fixtures belong to the AdaptiveSourceProjection record.

## Open questions

none
