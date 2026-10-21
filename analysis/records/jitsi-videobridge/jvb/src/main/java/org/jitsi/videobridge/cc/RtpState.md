---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java
lang: java
loc: 52
kind: source
priority: 0
target: bridge
subsystem: media.projection
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjection.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameProjection.kt]]"
---

## Purpose

An immutable snapshot of the egress RTP stream: the target SSRC, the highest sequence number sent, and the highest timestamp sent (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RtpState.java:26-39). It is the token passed from one projection context to its successor on a context switch, so the receiver sees one continuous stream across codec or simulcast-mode changes.

## In the system

`AdaptiveSourceProjection.getRtpState` produces it before every context switch: it asks the old context, or seeds `(targetSsrc, 1, 1)` when no context exists yet (AdaptiveSourceProjection.java:348-364). Every context constructor consumes it: Generic (GenericAdaptiveSourceProjectionContext.java:111-122), VP8 (VP8AdaptiveSourceProjectionContext.java:75-87), and the VP9 and AV1-DD Kotlin contexts (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt, jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt). Contexts return an updated state through `getRtpState()` (AdaptiveSourceProjectionContext.java:77-81). This is the class behind docs/02-media-plane.md#4.4 item 4 ("the old context hands its RTP state to the new context").

## Behavior notes

1. Three public final fields: `ssrc` (long), `maxSequenceNumber` (int, 16-bit RTP value), `maxTimestamp` (long, 32-bit RTP value). No wraparound bookkeeping lives here (RtpState.java:29-39).
2. Values are "highest sent" in the serial-number sense, not plain maxima. Producers use wraparound-safe comparisons, for example GenericAdaptiveSourceProjectionContext.java:210-220 (RtpUtils comparisons).
3. The initial seed uses sequence number 1 and timestamp 1, with an upstream TODO questioning whether random start values are needed (AdaptiveSourceProjection.java:350-358). Ports must keep the deterministic seed unless a requirement says otherwise.

## Rust design

`struct RtpState { ssrc: u32, max_sequence_number: u16, max_timestamp: u32 }`, `Copy` and `Clone`. Use narrow integer types instead of Java's `long`/`int`; the fields are wire-width values. Keep it in `bridge::cc` next to the context trait. Construction is per context switch, not per packet, so no pooling is needed.

## Performance opportunities

None applies. A `Copy` struct of 10 bytes created only on context switches. Checklist (docs/10-performance-playbook.md#5): zero per-packet allocations, copies, locks, or syscalls.

## Tests and fixtures

No dedicated upstream test. Coverage comes from the projection tests that force context switches: `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java` and the VP9/AV1 equivalents. That is the written reason for the empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

none
