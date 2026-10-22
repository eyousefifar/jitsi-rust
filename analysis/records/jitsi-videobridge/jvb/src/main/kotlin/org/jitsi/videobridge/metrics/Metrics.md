---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt
lang: kt
loc: 53
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [prometheus-metrics, colibri-stats]
rust_crates: [metrics, tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/JvmMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/QueueMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/ConferencePacketStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---

## Purpose

The metrics lifecycle hub. It reads the stats interval from config, owns the single-thread scheduler that runs metric update tasks, and exposes one global lock shared by updaters and readers.

## In the system

`Main.main` calls `Metrics.start()` at boot (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:76) and `Metrics.stop()` at teardown (Main.kt:201). `start()` registers the JVM update task when `videobridge.stats.jvm.enabled` is set and calls `QueueMetrics.init()` (Metrics.kt:43-48). `Main` registers the periodic `VideobridgePeriodicMetrics.update` task on `metricsUpdater` (Main.kt:114-116). Every reader of the container snapshot takes `Metrics.lock` (VideobridgeMetricsContainer.kt:27,34; VideobridgeStatisticsShim.kt:136; ConferencePacketStats.kt:31 reads the interval).

## Behavior notes

1. `interval` comes from config key `videobridge.stats.interval` as a `Duration` (Metrics.kt:26-28).
2. The updater runs on one dedicated single-thread scheduled executor; the comment says updates must not block anywhere (Metrics.kt:30-34).
3. `lock` is the `MetricsUpdater` object itself, reused as the global metrics lock (Metrics.kt:36-41).
4. `stop()` stops the updater then shuts the executor down (Metrics.kt:49-52).
5. JVM metrics updates are conditional on `JvmMetrics.enable`; `QueueMetrics.init()` always runs (Metrics.kt:44-47).

## Rust design

One `Metrics` module in the bridge app crate: an interval `Duration` from config, a `tokio` interval task that runs registered update closures, and a `MetricsLock` guard type (`RwLock<()>` or plain `Mutex<()>`) shared by the periodic updater and HTTP readers. The JVM/executor detail disappears; the tokio timer replaces `MetricsUpdater`. The lock survives because the colibri/stats and /metrics HTTP handlers must observe a consistent snapshot (see VideobridgeMetricsContainer record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | This code runs once per stats interval on a background task, never per packet; the lock exists to serialize rare snapshots (docs/10 §5 item 3 does not apply). |

## Tests and fixtures

No upstream unit tests cover this file (none exist under `jvb/src/test` for the metrics package). A Rust test asserts the periodic task fires at the configured interval and that `start` is idempotent; no fixtures needed.

## Open questions

none.
