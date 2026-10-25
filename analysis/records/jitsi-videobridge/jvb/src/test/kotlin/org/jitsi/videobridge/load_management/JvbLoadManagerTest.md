---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt
lang: kt
loc: 132
kind: test
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: [last-n, "load-management"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt]]"
---
## Purpose

State machine for load updates: when an overloaded update triggers "reduce load", impact-time debouncing, and recovery-threshold hysteresis.

## In the system

Extends ConfigTest; observes `reduceLoad`/recovery calls on a recorder. LastNReducer is the action target (linked test).

## Behavior notes

1. An update below the overloaded threshold triggers no action (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt:47-52).
2. An overloaded update triggers exactly one reduce-load call; a second overloaded update inside the impact window triggers nothing, but after the impact time elapses it triggers again (lines 54-75).
3. Overloaded-but-below-recovery-threshold updates do not trigger new calls; only a load below the recovery threshold allows recovery (lines 76-95+).
2. Structure (citation-gate pass, grep-verified): the file declares `JvbLoadManagerTest` (JvbLoadManagerTest.kt:29), `MockLoadMeasurement` (JvbLoadManagerTest.kt:122).

## Rust design

Port as `crates/bridge/tests/jvb_load_manager_test.rs` with tokio paused time for the impact window. Vectors: the load values and the two time windows.

## Performance opportunities

none applies — hysteresis logic test.

## Tests and fixtures

Port as-is.

## Open questions

none
