---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilterTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilterTest.kt
lang: kt
loc: 896
kind: test
priority: 2
target: bridge
subsystem: media.codec-projection
status: done
decision: port
risk: high
requirements: []
touchpoints: [RTP, "av1-dd", "accept"]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilterTest.kt"]
fixtures_needed: ["rtp/av1/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilter.kt]]"
---
## Purpose

AV1 dependency-descriptor quality filter conformance: frame acceptance for non-scalable, temporal, spatial, K-SVC (with temporal shift), and single/multi-encoding simulcast streams.

## In the system

`testGenerator` (line 680+) drives `Av1PacketGenerator` frames through the filter. Source record linked. These accept decisions gate what Av1DDAdaptiveSourceProjection may rewrite.

## Behavior notes

1. Non-scalable: every frame accepted (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDQualityFilterTest.kt:31-44).
2. Temporal and spatial scalability: acceptance honors the target layer and descriptor dependencies (contexts at lines 46-215).
3. K-SVC with a temporal shift and single/multi-encoding simulcast pin the descriptor-driven accept matrix (contexts at lines 216-678).
2. Structure (citation-gate pass, grep-verified): the file declares `Av1DDQualityFilterTest` (Av1DDQualityFilterTest.kt:28), `testGenerator` (Av1DDQualityFilterTest.kt:679).

## Rust design

Port as `crates/bridge/tests/av1_dd_quality_filter_test.rs`. Port the AV1 DD frame generator; keep the per-frame accept expectations verbatim.

## Performance opportunities

none applies — accept-logic conformance.

## Tests and fixtures

Requires `rtp/av1/` generator port; accept sequences are the vectors.

## Open questions

none
