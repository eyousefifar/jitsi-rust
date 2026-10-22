---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt
lang: kt
loc: 84
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: low
requirements: []
touchpoints: ["ReceiverVideoConstraints", "last-n"]
rust_crates: [rustc_hash]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt]]"
---

## Purpose

Tests the max-height reduction over per-endpoint `VideoConstraints` with add/update/remove, including the `-1` (LastN disabled) sentinel.

## In the system

Pure map test with `vc(maxHeight)` helper (`VideoConstraints(maxHeight, 30.0)`). Consumed by allocation to pick the forwarded layer.

## Behavior notes

1. Adding constraints tracks the running max: 0→1→2→3; removing the max holder falls back correctly (3→2, then 2→4 via a new bigger entry, 4→3→2→0) (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt:29-51).
2. `-1` values are tracked: an empty map reports -1, and a -1 entry wins as the maximum (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt:54-60).
3. Updating an existing key recomputes the max without stale values: 1→2, drop to 1, remove to -1, re-add chain back to 2 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt:62-79).

## Rust design

Port as `crates/bridge/tests/receiver_constraints_map_test.rs`. Copy the exact maxHeight sequences as vectors; assert the -1 sentinel semantics.

## Performance opportunities

none applies — small-map correctness test.

## Tests and fixtures

Port as-is.

## Open questions

none
