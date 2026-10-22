---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt
lang: kt
loc: 223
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt]]"
---

## Purpose

Acceptance test for `KeyframeCostTracker`: frame folding after a 250 ms grace period, warm-up after 1 s, mean-keyframe EWMA (alpha 0.75), stream and keyframe bitrate windows, and timestamp-wrap handling.

## In the system

Tests `KeyframeCostTracker.observe(timestamp, length, isKeyframe, nowMs)` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]). Consumed by `VideoBitrateCalculatorTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt]]).

## Behavior notes

1. A keyframe folds in once the grace period (250 ms) passes since its last packet; size is the sum of all its packets, including late-marked and out-of-order first packets (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt:35-50, 100-120).
2. Packets arriving after their frame folded are ignored; a timestamp jump backwards by more than a second starts a new timeline instead of being treated as reordering (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt:132-153).
3. The mean weights the newest keyframe at alpha 0.75 (8000*0.75 + 16000*0.25); keyframe and stream bitrates share the same activity window and decay to 0 after 60 s without keyframes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt:155-180).
4. Warm-up: a stream is warm 1 s after activation, bitrate windows span at least the warm-up so short bursts are not inflated; after a full idle window the stream goes cold again; RTP wrap (0xffff_ff00 -> 100) folds the pre-wrap frame (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt:182-221).

## Rust design

Port as `crates/bridge::pipeline::keyframe_cost_tracker::tests` with explicit `now_ms` parameters (already clock-free). Keep the vector literals: frame timing tables (0/33/300 ms), the alpha blend, the `getKeyframeBitrate(1300)` bps formula `(2000*8*1000)/1300`, and the wrap pair.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::keyframe_cost_tracker::tests`. Risk medium: many interacting timing rules, so port all 13 contexts, not a sample. No fixtures.

## Open questions

none
