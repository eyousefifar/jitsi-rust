---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt
lang: kt
loc: 45
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [prometheus-metrics]
rust_crates: [metrics, axum]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
---

## Purpose

The bridge's Prometheus registry. It fixes the metric namespace `jitsi_jvb` and serializes scrapes against metric updates with the shared metrics lock.

## In the system

A private-constructor singleton, exposed as `VideobridgeMetricsContainer.instance` (VideobridgeMetricsContainer.kt:38-44). Every metric in the codebase registers through `instance.registerCounter/registerLongGauge/...` (VideobridgeMetrics.kt:22; QueueMetrics.kt:21; JvmMetrics.kt:23; EndpointConnectionStatusMonitor.kt:158; ColibriQueue.kt:110). It extends the library class `org.jitsi.metrics.MetricsContainer` (external `jitsi-metrics` dependency, not in `reference/`). The HTTP layer renders it for `/metrics` via `getPrometheusMetrics` and for colibri stats via the shim's read of the same registry (VideobridgeStatisticsShim.kt:87-89).

## Behavior notes

1. The namespace is `jitsi_jvb`, so every registered name is served as `jitsi_jvb_<name>` (VideobridgeMetricsContainer.kt:23).
2. `getPrometheusMetrics(contentType)` runs inside `synchronized(Metrics.lock)` so a scrape cannot race the periodic updater (VideobridgeMetricsContainer.kt:26-30).
3. `jsonString` (the JSON text export) takes the same lock (VideobridgeMetricsContainer.kt:32-36).
4. There is no other logic; the class exists only for the namespace and the two lock-taking overrides.

## Rust design

A `MetricsRegistry` in the bridge crate: the `metrics` crate's recorder plus a Prometheus exporter handle, with `namespace = "jitsi_jvb"` applied at export so scraped names match upstream byte for byte. The two export functions take the same `MetricsLock` guard from the Metrics module, preserving fact 2-3 semantics: a scrape is a consistent snapshot, never a torn mix of before/after update values.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Snapshot export from lock-free atomics so scrapes never block updater or packet-path increments. | Removes scrape-vs-update contention; protects tail latency of both. | Low | docs/10 §5 item 3: the only lock in the metrics system runs per scrape and per update; keeping increments atomic and taking the lock only around export preserves snapshot semantics at zero hot-path cost. |

## Tests and fixtures

No upstream tests exist for this file. A Rust test exports the registry and asserts every name carries the `jitsi_jvb_` prefix and that a concurrent update during a scrape is serialized; no fixtures.

## Open questions

none.
