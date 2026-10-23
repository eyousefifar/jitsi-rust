---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt
lang: kt
loc: 45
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
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuLoadSampler.kt]]"
---
## Purpose

The `JvbLoadMeasurement` for CPU usage: a 0..1 fraction of system CPU load, with its two
config thresholds.

## In the system

Produced by `CpuLoadSampler` (plus steal, see the JvbLoadManager record) and used as the
threshold type by `CpuUsageLoadManager`
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:157-161,188-203).

## Behavior notes

1. `getLoad()` returns the wrapped value; `div` requires the same concrete type and divides
   raw values (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt:22-29).
2. `toString` formats as a two-decimal percentage (CpuMeasurement.kt:31).
3. Config keys `...cpu-usage.load-threshold` and `...cpu-usage.recovery-threshold` convert
   doubles into measurements (CpuMeasurement.kt:34-43).

## Rust design

Port as `CpuMeasurement(f64)` implementing the shared `LoadMeasurement` trait (see the
`JvbLoadMeasurement` record); the trait makes cross-type division a compile error instead
of the fact-1 runtime check. Keep the config keys for parity.

## Performance opportunities

none applies — allocation-free value reads once per 10 s tick.

## Tests and fixtures

No dedicated upstream test. Division semantics are pinned through the ported
`JvbLoadManagerTest` stress math; the port covers it in the load-manager unit test.

## Open questions

- none
