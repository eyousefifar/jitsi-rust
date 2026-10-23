---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimits.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimits.kt
lang: kt
loc: 36
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: [last-n]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt]]"
---
## Purpose

A config-driven lookup table that caps Last-N by conference size: bigger conferences get a
smaller Last-N limit. Pure allocation-policy input.

## In the system

`Prioritize` (forwarding-stage allocation) queries the singleton on every allocation pass
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt:22,95).

## Behavior notes

1. The config key `videobridge.load-management.conference-last-n-limits` is a map of
   size-to-limit entries, converted into a `TreeMap<Int, Int>` sorted by conference size
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimits.kt:24-29).
2. `getLastNLimit(size)` returns the value of the largest key <= size, or -1 (unlimited)
   when size is below the smallest key
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimits.kt:31).
3. One global singleton exists (line 34).

## Rust design

Port as a sorted `Vec<(usize, i32)>` plus `partition_point` behind the allocation config.
`-1` becomes the `LAST_N_UNLIMITED` sentinel, matching the `JvbLastN` convention. No locks.

## Performance opportunities

none applies — one binary search per allocation pass, which runs per media-stream change,
not per packet.

## Tests and fixtures

Port `ConferenceSizeLastNLimitsTest.kt` (floor-entry semantics, out-of-order config).
Fixture: none.

## Open questions

- none
