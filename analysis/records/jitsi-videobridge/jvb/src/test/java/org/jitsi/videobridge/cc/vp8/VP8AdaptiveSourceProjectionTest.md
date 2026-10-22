---
id: jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java
repo: jitsi-videobridge
path: jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java
lang: java
loc: 1208
kind: test
priority: 2
target: bridge
subsystem: media.codec-projection
status: done
decision: port
risk: high
requirements: []
touchpoints: [RTP, "vp8-picture-id", "vp8-tl0picidx", "projection"]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java"]
fixtures_needed: ["rtp/vp8/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/vp9/Vp9Frame.md]]"
---

## Purpose

The VP8 adaptive projection conformance suite: in-order and out-of-order acceptance/rewriting of temporal-layer streams, with exact sequence number, timestamp, picture-id, and TL0PICIDX deltas.

## In the system

Drives `VP8AdaptiveSourceProjection` via `Vp8PacketGenerator` synthetic RTP packets. Sibling of the Kotlin VP9/AV1 projection tests; results feed what Endpoint forwards downstream.

## Behavior notes

1. A single accepted packet is rewritten to seq 10001, ts 1003000, pictureId 0, temporalLayerIndex 0 (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java:42-68).
2. In-order projection rewrites each accepted packet with running seq/ts and wrapped picture-id/TL0PICIDX counters; rejected frames keep expected values from the generator (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java:70-121).
3. Out-of-order runs assert `RtpUtils.isNewerSequenceNumberThan` ordering and negative extended-picture-id deltas between consecutive accepted packets, with timestamp offsets applied via `applyTimestampDelta` (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java:147-258).
4. Slightly-too-old packets may still be accepted (the suite deliberately does not assert rejection there) (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java:202-208).

## Rust design

Port as `crates/bridge/tests/vp8_projection_test.rs`. Port `Vp8PacketGenerator` (hex payload builders, e.g. "cafebabe" payloads and VP8 descriptor bytes) and the `ProjectedPacket` bookkeeping. Vectors: the (seq, ts, picId, tl0PicIdx) expectation tuples.

## Performance opportunities

none applies — correctness conformance for the rewrite path.

## Tests and fixtures

Requires `rtp/vp8/` fixture builders (port the generator, do not hand-freeze bytes). All expectation tables at lines 100-260 are the port target.

## Open questions

none
