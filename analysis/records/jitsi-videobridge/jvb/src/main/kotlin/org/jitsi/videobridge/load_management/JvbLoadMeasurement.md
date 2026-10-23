---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt
lang: kt
loc: 31
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt]]"
---
## Purpose

The load-measurement interface: a load value plus a division operator used for stress
(measurement / threshold). Two implementations exist: packet rate and CPU usage.

## In the system

`JvbLoadManager<T : JvbLoadMeasurement>` is generic over it
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:38-43,108).
It fixes the config base `videobridge.load-management.load-measurements` (line 29).

## Behavior notes

1. The interface is `getLoad(): Double` and `operator div(other): Double`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt:23-26).
2. Both implementations throw `UnsupportedOperationException` on cross-type `div`
   (PacketRateMeasurement.kt:25-30, CpuMeasurement.kt:24-29).

## Rust design

Port as a trait `LoadMeasurement { fn load(&self) -> f64 }` plus a generic stress helper
dividing same-typed values. The generic bound removes the runtime type check of fact 2 by
construction.

## Performance opportunities

none applies — interface declaration only.

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

- none
