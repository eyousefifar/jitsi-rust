---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt
lang: kt
loc: 1615
kind: test
priority: 2
target: bridge
subsystem: media.codec-projection
status: done
decision: port
risk: high
requirements: []
touchpoints: [RTP, "av1-dd", "projection"]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/av1/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDAdaptiveSourceProjectionContext.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/av1/Av1DDFrameMap.kt]]"
---

## Purpose

AV1 DD projection conformance: accept/rewrite decisions for temporal and SVC streams including filtered (quality-dropped) frames and huge-frame fragmentation.

## In the system

`Av1PacketGenerator` plus `runInOrderTest(generator, targetIndex, expectAccept)` (lines 49-111); named scenarios from `simpleNonScalableTest` through `largerTemporalFilteredSvcTest` (lines 113-209+).

## Behavior notes

1. `singlePacketProjectionTest` pins the base rewrite of one accepted packet (Av1DDAdaptiveSourceProjectionTest.kt:49-70).
2. `runInOrderTest` takes an `expectAccept: (FrameInfo) -> Boolean` predicate, so accept logic lives next to each scenario (Av1DDAdaptiveSourceProjectionTest.kt:72-111).
3. Filtered scenarios (`filteredTemporalProjectionTest`, `filteredSvcTest`, ...) assert that frames excluded by the quality filter are neither accepted nor rewritten (Av1DDAdaptiveSourceProjectionTest.kt:129-209).
4. `hugeFrameTest` covers a frame spanning many packets (Av1DDAdaptiveSourceProjectionTest.kt:153-159).

## Rust design

Port as `crates/bridge/tests/av1_projection_test.rs` with the generator and per-scenario accept predicates. Largest AV1 suite; mirrors the VP9 suite structure.

## Performance opportunities

none applies — rewrite correctness test.

## Tests and fixtures

Requires `rtp/av1/` generator port.

## Open questions

none
