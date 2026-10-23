---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/StealDetection.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/StealDetection.kt
lang: kt
loc: 78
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
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt"
fixtures_needed: ["proc/stat-sample.txt"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt]]"
---
## Purpose

Detects CPU steal time from `/proc/stat` and reports it as a `CpuMeasurement` the CPU load
manager adds to its sample. Linux-only; the instance is null elsewhere.

## In the system

Used only by `CpuUsageLoadManager` when `detect-cpu-steal` is on
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:194-198).
It exports a `cpu_steal` gauge (StealDetection.kt:64-70).

## Behavior notes

1. It reads the aggregate `cpu ` line; total is the sum of all numeric columns, steal is
   column 7 (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/StealDetection.kt:52-62).
2. Missing file, malformed line, or fewer than 8 columns returns `CpuMeasurement(0.0)`
   without changing state (StealDetection.kt:26-31,52-58).
3. The first successful call records the baseline and returns 0.0 (StealDetection.kt:33-36).
4. Steal fraction is `stealDelta / totalDelta`, 0.0 unless both deltas are positive; state
   advances only after a successful read. Constructed only on Linux (lines 38-49,72-74).

## Rust design

Port as a struct holding the previous `(total, steal)` pair, reading `/proc/stat` with
`std::fs`. Keep facts 1-4 exactly; the test pins them. Non-Linux returns `None`.

## Performance opportunities

none applies — one file read per 10 s tick, off the packet path.

## Tests and fixtures

Port `StealDetectionTest.kt` (delta math, malformed input, baseline) against a fixture in
`/proc/stat` format: `proc/stat-sample.txt`.

## Open questions

- none
