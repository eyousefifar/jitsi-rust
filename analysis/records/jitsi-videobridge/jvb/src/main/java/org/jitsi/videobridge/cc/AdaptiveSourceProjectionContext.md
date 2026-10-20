---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java
lang: java
loc: 99
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
---

## Purpose

The per-codec contract of the projection engine. One implementation projects one video source of one payload type: it decides per-packet acceptance against a target quality index, rewrites RTP and RTCP so the receiver sees one continuous stream, reports its egress RTP state for handover, and exposes debug state (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java:23-36).

## In the system

`AdaptiveSourceProjection` owns exactly one context instance at a time and selects the implementation from the packet class on arrival (AdaptiveSourceProjection.java:248-343). Implementations: `GenericAdaptiveSourceProjectionContext` (non-scalable streams), `VP8AdaptiveSourceProjectionContext` (VP8 simulcast/temporal scalability), and the Kotlin `Vp9AdaptiveSourceProjectionContext` and `Av1DDAdaptiveSourceProjectionContext`. docs/02-media-plane.md#4.4 rows 1-3 describe this split. docs/07-rust-port-architecture.md#3.3 lists the codec contexts as hand ports ("highest fidelity risk").

## Behavior notes

1. `accept(packetInfo, targetIndex)` returns whether to forward the packet. The context may raise its keyframe need inside this call (AdaptiveSourceProjectionContext.java:39-46).
2. `needsKeyframe()` is a separate query. The caller checks it on every packet, accepted or not, and gates it on the target index (AdaptiveSourceProjectionContext.java:48-53; AdaptiveSourceProjection.java:183-199).
3. `rewriteRtp(packetInfo)` mutates the packet in place and may throw `RewriteException` (AdaptiveSourceProjectionContext.java:55-66).
4. `rewriteRtcp(rtcpSrPacket)` rewrites one RTCP SR; the boolean return means accept (true) or drop (false) (AdaptiveSourceProjectionContext.java:68-75).
5. `getRtpState()` returns the handover snapshot consumed by the next context's constructor (AdaptiveSourceProjectionContext.java:77-81; RtpState.java:18-21).
6. `getPersistentState()` has a default null implementation. Only the AV1-DD context uses it, to survive context switches back and forth; `AdaptiveSourceProjection.savePersistentState` stores it keyed by context class (AdaptiveSourceProjectionContext.java:83-92; AdaptiveSourceProjection.java:366-386).
7. `getDebugState()` returns a JSON object for diagnostics (AdaptiveSourceProjectionContext.java:94-98).
8. unverified: thread-safety contract. The Javadoc of implementors claims thread safety via `synchronized` (for example VP8AdaptiveSourceProjectionContext.java:37), while upstream comments also state only one thread touches the accept path (GenericAdaptiveSourceProjectionContext.java:128-131).

## Rust design

A Rust trait `ProjectionContext` in `bridge::cc`:

```rust
trait ProjectionContext {
    fn accept(&mut self, pkt: &mut VideoPacket, target_index: i32) -> bool;
    fn needs_keyframe(&self) -> bool;
    fn rewrite_rtp(&mut self, pkt: &mut VideoPacket) -> Result<(), RewriteError>;
    fn rewrite_rtcp(&mut self, sr: &mut RtcpSrPacket) -> bool;
    fn rtp_state(&self) -> RtpState;
    fn persistent_state(&self) -> Option<PersistentState> { None }
}
```

Differences from Java, all safe: `&mut self` replaces `synchronized` because one endpoint task owns the context (R-mx-006, docs/07 section 4 item 3). `PacketInfo` disappears from the trait; Rust passes the typed video packet directly. Debug state uses `serde::Serialize` on an implementor struct instead of Jackson `ObjectNode`; it stays off the hot path. `PersistentState` is an enum (today only the AV1 variant exists) instead of `Object`.

## Performance opportunities

None applies. This file defines an interface; it runs no code. Checklist (docs/10-performance-playbook.md#5) is answered per implementation: Generic, VP8, VP9, AV1-DD records. The one interface-level constraint: implementations must not allocate on the per-packet path (docs/07 R-ar-003).

## Tests and fixtures

No test targets the interface in isolation; each implementation's tests exercise it (`jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java`, `jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt`, `jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt`). That is the written reason for the empty `tests_to_port` (docs/11 section 3.1 rule 2). Shared `rtp/` fixtures (VP8/VP9/AV1 packets with layer metadata) are needed before those ports pass.

## Open questions

none
