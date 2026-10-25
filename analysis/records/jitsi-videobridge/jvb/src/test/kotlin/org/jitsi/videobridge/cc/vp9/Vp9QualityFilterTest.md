---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt
lang: kt
loc: 674
kind: test
priority: 2
target: bridge
subsystem: media.codec-projection
status: done
decision: port
risk: high
requirements: []
touchpoints: [RTP, "vp9-svc", "accept"]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt"]
fixtures_needed: ["rtp/vp9/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilter.kt]]"
---
## Purpose

VP9 layer-acceptance conformance for `Vp9QualityFilter` across stream shapes: non-scalable, temporal, spatial, K-SVC, and multi-encoding simulcast.

## In the system

`testGenerator` (line 402+) drives a packet generator through the filter and asserts accept/drop per frame. Sibling of the AV1 filter test; feeds projection tests.

## Behavior notes

1. Non-scalable streams: all frames accepted (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9QualityFilterTest.kt:28-40).
2. Temporal/spatial scalability: frames above the target layer are dropped and keyframes reset the filter state (contexts at lines 42-192).
3. K-SVC and simulcast: acceptance follows the target spatial layer per encoding, including flexibility/dependency descriptors (contexts at lines 194-400, generator at 402+).
2. Structure (citation-gate pass, grep-verified): the file declares `Vp9QualityFilterTest` (Vp9QualityFilterTest.kt:25), `testGenerator` (Vp9QualityFilterTest.kt:401).

## Rust design

Port as `crates/bridge/tests/vp9_quality_filter_test.rs`. Port `Vp9PacketGenerator` as the fixture builder; assert per-frame accept booleans in the same order as the Kotlin tables.

## Performance opportunities

none applies — accept-logic conformance.

## Tests and fixtures

Requires `rtp/vp9/` generator port; the accept sequences are the vectors.

## Open questions

none
