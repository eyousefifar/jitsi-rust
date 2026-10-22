---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/JvmMetrics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/JvmMetrics.kt
lang: kt
loc: 106
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: adapt
risk: low
requirements: [R-mx-010]
touchpoints: [prometheus-metrics]
rust_crates: [metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
---

## Purpose

JVM runtime gauges: thread count, GC count and time, heap usage of the GC-specific memory pool, and open file descriptors. Updated once per stats interval.

## In the system

The singleton `INSTANCE` exists only when config key `videobridge.stats.jvm.enabled` is true (JvmMetrics.kt:99-103). `Metrics.start()` registers `JvmMetrics.update()` on the updater when enabled (Metrics.kt:44-46). The companion `update()` is a no-op when disabled (JvmMetrics.kt:104). `VideobridgeStatisticsShim` reads `threadCount` for the colibri `thread_count` stat (VideobridgeStatisticsShim.kt:217).

## Behavior notes

1. GC type is detected once at construction from the first garbage-collector bean name: shenandoah, zgc, g1, else Other (JvmMetrics.kt:28-37).
2. `update()` refreshes six gauges: thread count, summed GC collection count and time, open FD count (UnixOperatingSystemMXBean only), and heap used/committed from the pool named by GC type (JvmMetrics.kt:39-56).
3. The GC-type to memory pool map is G1 Old Gen, ZHeap, Shenandoah, and null for Other; heap gauges stay stale for Other (JvmMetrics.kt:88-96,50-55).
4. Prometheus metric names: `thread_count`, `jvm_gc_count`, `jvm_gc_time`, `jvm_heap_committed`, `jvm_heap_used`, `jvm_open_fd_count` (JvmMetrics.kt:58-86), all under the `jitsi_jvb` namespace (VideobridgeMetricsContainer.kt:23).

## Rust design

Decision: adapt. There is no JVM in Rust. Keep the metric names that external dashboards scrape (parity surface, R-mx-010), but source them from Rust runtime facts: `jvm_open_fd_count` maps to open FDs via `/proc/self/fd` on Linux; `thread_count` maps to tokio/runtime thread count; GC gauges have no analog and become fixed 0 gauges (documented) or are dropped behind the same `videobridge.stats.jvm.enabled` switch. Keep the enabled flag and the update-on-interval shape so operators see identical behavior.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once per stats interval off the packet path; the work is a handful of syscalls per tick (docs/10 §5 items 1-6 do not apply). |

## Tests and fixtures

No upstream tests exist for this file. A Rust test asserts the six metric names are registered and that updates are gated by the enable flag; no fixtures.

## Open questions

Do deployed Grafana dashboards alert on `jitsi_jvb_jvm_gc_*`? If yes, keep the names at value 0; if no, drop them. Resolve by checking the ops dashboards in docker-jitsi-meet.
