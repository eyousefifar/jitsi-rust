---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt
lang: kt
loc: 63
kind: test
priority: 2
target: bridge
subsystem: shared.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTracker.kt]]"
---

## Purpose

Tests the boolean state time accumulator used for oversending and similar "time spent in state" statistics.

## In the system

No upstream source record exists; the tracker is a util consumed by load management. Test uses an injected clock (`InstantSource`) so durations are deterministic.

## Behavior notes

1. A fresh tracker reports `totalTimeOn() == 0` and `totalTimeOff() == 0` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt:31-33).
2. Each state change attributes elapsed time to the previous state: 5s then 5s in "on" accumulates 10s of on-time and 0 off-time (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt:37-43).
3. After switching off and elapsing time, off-time accumulates while on-time is frozen at 15s (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt:45-53).

## Rust design

Port as `crates/bridge/tests/boolean_state_time_tracker_test.rs` (or a unit test next to the util) with an injectable `Instant`-like clock. Mirror the 5s/10s/15s sequence.

## Performance opportunities

none applies — util unit test.

## Tests and fixtures

Port as-is; the second-granularity durations are the vectors.

## Open questions

none
