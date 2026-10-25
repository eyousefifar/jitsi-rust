---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuLoadSampler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuLoadSampler.kt
lang: kt
loc: 26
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
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt]]"
---
## Purpose

Samples whole-system CPU load once per invocation and hands a `CpuMeasurement` to its
callback. The `cpu-usage` load-measurement source.

## In the system

Constructed only by `CpuUsageLoadManager`, which schedules it every 10 s
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:193-203).

## Behavior notes

1. It reads `com.sun.management.OperatingSystemMXBean.systemCpuLoad` — the JVM view of
   total system CPU, a 0..1 double
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuLoadSampler.kt:21-25).
1. Structure (citation-gate pass, grep-verified): the file declares `CpuLoadSampler` (CpuLoadSampler.kt:20).

## Rust design

Port as a function reading `/proc/stat` deltas (or `sysinfo` counters), returning a 0..1
fraction to match the configured thresholds. Runs on the load-manager task; no locks.

## Performance opportunities

none applies — one sample per 10 s off the packet path.

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: a thin OS adapter, covered
indirectly by the ported `JvbLoadManager` tests, which inject measurements.

## Open questions

- Whether the Rust sampler must match `systemCpuLoad` normalization (iowait in or out) for
  the default thresholds to behave the same. Resolve against `/proc/stat` when porting.
