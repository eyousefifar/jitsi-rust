---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java
lang: java
loc: 35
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
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionContext.kt]]"
---

## Purpose

The checked error type for "the projection failed to rewrite this RTP packet". It carries no state beyond an optional message (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/RewriteException.java:23-34).

## In the system

`AdaptiveSourceProjectionContext.rewriteRtp` declares it (AdaptiveSourceProjectionContext.java:65-66). `AdaptiveSourceProjection.rewriteRtp` propagates it (AdaptiveSourceProjection.java:393-401). The VP8 context is the only implementor that throws it, from four sites: non-VP8 packet, packet without picture ID, frame aged off the map, and frame without a projection (VP8AdaptiveSourceProjectionContext.java:679, 687, 695, 701). The sole catcher is `PacketHandler.transformRtp`, which logs a warning and reports the packet as failed so the caller drops it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:85-96).

## Behavior notes

1. It extends `Exception`, so it is checked in Java and part of every context's signature (RewriteException.java:23-25).
2. Two constructors exist: no-arg and message-only (RewriteException.java:26-34). No site uses a cause or structured data. unverified: exact call-site split between the two constructors.

## Rust design

Replace with a `RewriteError` enum in `bridge::cc`: variants `NotVp8`, `MissingPictureId`, `FrameAgedOff`, `NoProjection`, plus a message for logs. Checked exceptions do not exist in Rust; `rewrite_rtp` returns `Result<(), RewriteError>`. The caller maps every error to a drop plus a `tracing::warn!`, matching PacketHandler.kt:96. Keep the enum `Copy`-cheap so error construction allocates nothing on the per-packet path.

## Performance opportunities

None applies. The type sits on the hot path only in failure cases. Checklist (docs/10-performance-playbook.md#5): constructions per packet are zero in steady state; no copies, locks, or syscalls are involved.

## Tests and fixtures

No upstream test targets this class directly; it is exercised by `jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java` only through the success path. That is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2). The Rust enum gets its coverage from the ported VP8 projection tests.

## Open questions

none
