---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTracker.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTracker.kt
lang: kt
loc: 72
kind: source
priority: 2
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTrackerTest.kt]]"
---
## Purpose

Accumulates total time spent in the on and off states of a boolean flag, computing the
live portion from the clock. Used for "time spent oversending" statistics.

## In the system

`BitrateController` holds one as `oversendingTimeTracker`, toggled with the oversending
flag (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:74).
It injects a `Clock`, which is how tests pin time.

## Behavior notes

1. Redundant transitions are no-ops: `on()` when already on and `off()` when already off do
   nothing (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/BooleanStateTimeTracker.kt:53-71).
2. A real transition closes the previous interval into `totalTimeOff`/`totalTimeOn` and
   moves `mostRecentStateChange` (BooleanStateTimeTracker.kt:53-71).
3. `totalTimeOn()`/`totalTimeOff()` add the open interval when currently in that state.
   All access synchronizes on one lock (BooleanStateTimeTracker.kt:31-49).

## Rust design

Port with plain fields and `&mut self` (the only caller is the allocator task, so the lock
can go). Keep the injectable clock, because the tests depend on it.

## Performance opportunities

none applies — called per allocation decision, not per packet.

## Tests and fixtures

Port `BooleanStateTimeTrackerTest.kt` (fixed-clock interval math, redundant toggles).
Fixture: none.

## Open questions

- none
