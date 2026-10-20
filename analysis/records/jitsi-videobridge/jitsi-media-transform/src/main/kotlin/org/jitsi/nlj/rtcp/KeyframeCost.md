---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt
lang: kt
loc: 63
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [PLI]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
---

## Purpose

An immutable value describing the measured cost of requesting one keyframe from a media source: mean keyframe size summed over the encodings currently sent, the total bitrate of those encodings, and the recent keyframe bitrate. Converts between cost, fraction of source bitrate, and request interval (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt:27-36).

## In the system

Produced by `VideoBitrateCalculator.getKeyframeCost(ssrc)`, which sums per-encoding tracker measurements and returns null when budget limiting is off or no encoding qualifies (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:119-151). Consumed by [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]].sourceWideLimit via `intervalAt` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:302-306). Config in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]].

## Behavior notes

1. `keyframeFraction` = keyframe bitrate over source bitrate, 0.0 when source bitrate is 0 (KeyframeCost.kt:38-39).
2. `keyframeFractionAt(interval)` = keyframe bits per second at that interval over source bitrate, 0.0 on zero bitrate or zero interval (KeyframeCost.kt:41-46).
3. `intervalAt(fraction)` returns the duration in which `keyframeSize` costs `fraction` of `sourceBitrate`, or null when budget or size is 0 (KeyframeCost.kt:48-55). The duration math is `DataSize atRate Bandwidth` = `Duration.ofNanos(bits / (bps / 1e9))` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt:32-35).
4. `toJson` emits keyframe bits, source and keyframe bps, and the fraction (KeyframeCost.kt:57-62). Node stats embed it (KeyframeRequester.kt:494-502; BitrateCalculator.kt:153-158).
5. Worked example from the test: 480000 bits at 15 percent of 1.2 Mbps gives a 2666 ms interval (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt:227-245).

## Rust design

`#[derive(Clone, Copy)] struct KeyframeCost { keyframe_bits: u64, source_bps: u64, keyframe_bps: u64 }` in the bridge crate. Methods `keyframe_fraction`, `keyframe_fraction_at(interval: Duration) -> f64`, `interval_at(fraction: f64) -> Option<Duration>` porting facts 1-3 with the same nanosecond arithmetic (fact 3). `u64` bits and bps: upstream `DataSize`/`Bandwidth` are `Long`-based, so no overflow change. Drop `toJson`; `tracing`/stats serialization belongs to the stats layer (docs/07 section 3.2).

## Performance opportunities

None applies. Pure arithmetic over three integers, called once per keyframe request sent (KeyframeRequester.kt:286-288); no allocation, no locks, no syscalls.

## Tests and fixtures

Covered by `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt` budget contexts (lines 222-300): the 2666 ms interval, the 4 s cap for a low-bitrate source, and the fraction readback. Port those as Rust unit tests over `interval_at`/`keyframe_fraction_at` with the exact numbers from fact 5.

## Open questions

none
