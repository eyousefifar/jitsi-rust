---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt
lang: kt
loc: 1849
kind: test
priority: 2
target: bridge
subsystem: media.codec-projection
status: done
decision: port
risk: high
requirements: []
touchpoints: [RTP, "vp9-svc", "projection"]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt"]
fixtures_needed: ["rtp/vp9/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9FrameProjection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.kt]]"
---
## Purpose

VP9 projection conformance: single-packet, in-order, and out-of-order projection of scalable streams, asserting seq/timestamp rewriting and accept/drop per packet.

## In the system

`Vp9PacketGenerator` produces frames; `runInOrderTest`/`runOutOfOrderTest`/`doRunOutOfOrderTest` (lines 76-302) drive the projection with target layer indices.

## Behavior notes

1. A single accepted packet is rewritten (first case at lines 54-74) with the generator's expected sequence number and timestamp.
2. In-order runs assert accept/rewrite per frame for each target layer (`simpleNonScalableTest` through `largerKsvcTest`, lines 304+).
3. Out-of-order runs assert that reordered packets are accepted only when their frame is still valid, with `initialOrderedCount` controlling the warm-up (Vp9AdaptiveSourceProjectionTest.kt:173-302).
2. Structure (citation-gate pass, grep-verified): the file declares `Vp9AdaptiveSourceProjectionTest` (Vp9AdaptiveSourceProjectionTest.kt:49), `singlePacketProjectionTest` (Vp9AdaptiveSourceProjectionTest.kt:54).

## Rust design

Port as `crates/bridge/tests/vp9_projection_test.rs`. Port the generator and the three run helpers; expectation tables stay inline. This plus the VP8 suite defines projection wire behavior for stock clients.

## Performance opportunities

none applies — rewrite correctness test.

## Tests and fixtures

Requires `rtp/vp9/` generator port.

## Open questions

none
