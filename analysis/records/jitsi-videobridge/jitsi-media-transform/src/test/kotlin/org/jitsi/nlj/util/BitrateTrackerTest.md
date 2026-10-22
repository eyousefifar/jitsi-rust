---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt
lang: kt
loc: 57
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
---

## Purpose

Acceptance test for `BitrateTracker` (5 s window, 100 ms bucket, FakeClock): the difference between rate-since-start and rate-over-full-window during window fill and age-out.

## In the system

Tests `BitrateTracker.update(bits, now)` and the two rate getters (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]).

## Behavior notes

1. A 500 kbit burst right after start reads 5 mbps via `getRate` (divides by elapsed 100 ms, not the window) but 100 kbps via `getRateOverFullWindow` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt:30-41).
2. Once the window has filled (5 s), both getters agree at 100 kbps (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt:42-48).
3. After the burst ages out (10 s more), `getRateOverFullWindow` reads 0 bps (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt:49-54).

## Rust design

Port as `crates/bridge::util::bitrate_tracker::tests` with the injected `Clock`. Keep the constructor tuple `(window=5s, bucket=100ms)` and the three probe times (100 ms, 5 s, 15 s).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::bitrate_tracker::tests`. Vector: `(500_000 bits @ t0)` probed at t0+100ms / +5s / +15s. No fixtures.

## Open questions

none
