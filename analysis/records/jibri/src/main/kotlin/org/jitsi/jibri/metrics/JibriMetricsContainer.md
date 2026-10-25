---
id: jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt
lang: kt
loc: 21
kind: source
priority: 1
target: recorder
subsystem: recorder.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [prometheus]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
---
## Purpose

The single metrics registry of jibri: one `MetricsContainer` with namespace `jitsi_jibri` (jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt:21). Every jibri counter and gauge registers here, which prefixes all Prometheus metric names.

## In the system

`JibriMetrics` registers all 15 metrics here ([jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]). `HttpApi` calls `getMetrics(accepts)` to serve `GET /metrics`, content-negotiated by Accept header, when `StatsConfig.enablePrometheus` is on (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:141-149).

## Behavior notes

1. Namespace `jitsi_jibri` becomes the prefix of every exported metric name (JibriMetricsContainer.kt:21).
2. `MetricsContainer` is an external library class (`org.jitsi.metrics`); its rendering internals (Prometheus text format vs OpenMetrics by Accept header) are unverified here and live outside reference/.
3. Registration is process-wide and static: the object is a Kotlin singleton, so duplicate registration is impossible and counts aggregate across instances (JibriMetricsContainer.kt:21; consumption at JibriMetrics.kt:121-180).

## Rust design

- One lazily-initialized `prometheus::Registry` plus a helper module that registers counters and int gauges under the `jitsi_jibri_` prefix. Expose `fn render(accept_header: &str) -> (String, ContentType)` mirroring `getMetrics(accepts)` for the `/metrics` handler (fact 2).
- Keep the namespace string exact; it is load-bearing for scraping configs.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Rendering runs once per scrape.

## Tests and fixtures

Reason tests_to_port is empty: no upstream unit test targets this file. Acceptance check: `/metrics` renders all names from the JibriMetrics record with the correct prefix. Golden fixture shared with that record.

## Open questions

1. Whether upstream's `getMetrics` returns OpenMetrics when the Accept header asks for it (fact 2) — resolve by testing a stock jibri deployment or reading the jitsi-metrics library; unverified until then. blocked: testing a stock jibri deployment or reading the jitsi-metrics library; unverified until then — not answerable statically in this pass

## 