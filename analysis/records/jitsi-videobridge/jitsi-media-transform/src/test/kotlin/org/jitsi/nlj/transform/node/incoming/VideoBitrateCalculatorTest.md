---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt
lang: kt
loc: 295
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt]]"
---

## Purpose

Acceptance test for `VideoBitrateCalculator`: keyframe-budget cost per source across K-SVC, simulcast, and unparsed-codec sources, gated by config and warm-up.

## In the system

Tests `VideoBitrateCalculator.processPacket`/`getKeyframeCost`/`getNodeStats` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]). Uses `withNewConfig("jmt.keyframe.budget.enabled=true")`, `MediaSourceDesc` layer tables, and `SetMediaSourcesEvent`. Shares timing semantics with `KeyframeCostTrackerTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt]]).

## Behavior notes

1. A K-SVC keyframe marked on spatial layer 0 costs the sum of all spatial layers (9 * 1000 * 8 bits after 3+2+4 packets); cost appears only once the stream has warmed (1 s), and is found via a secondary (RTX) SSRC too (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt:92-119).
2. The node stats JSON exposes `keyframe_budget_enabled`, a `keyframe_tracker_<ssrc>` object (num_keyframes, mean/last keyframe bits, stream_bitrate_bps, warm, frames_in_flight, newest_frame_*), and a `keyframe_cost_<ssrc>` object (keyframe_bits, keyframe_bitrate_bps, keyframe_fraction) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt:120-137).
3. Simulcast: the cost is one keyframe summed across encodings (3*1000 + 2*1000 bytes), source bitrate counts everything sent; when one encoding stops, the mean applies the 0.75/0.25 EWMA and bitrate comes only from live encodings; removing the source clears the cost (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt:148-201).
4. Unparsed-codec packets still count towards source bitrate but not keyframe size; an encoding with no keyframe seen is excluded from both; with the budget disabled there is no cost and no tracker stats (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt:204-265).

## Rust design

Port as `crates/bridge::pipeline::video_bitrate_calculator::tests`. Replace MockK-free fake packets with Rust enums (`Parsed`/`Unparsed`) matching `FakeParsedVideoPacket`/`FakeVideoPacket` fields. Config gate becomes a constructor flag instead of HOCON.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::video_bitrate_calculator::tests`. Vectors: the K-SVC layer table (180<<sid, soft deps off), the interleaved simulcast send list, and the EWMA blend `24000*0.75 + 8000*0.25`. Risk medium: port all four source-shape contexts plus the disabled branch.

## Open questions

none
