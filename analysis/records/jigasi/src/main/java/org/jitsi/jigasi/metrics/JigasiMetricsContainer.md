---
id: jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java
lang: java
loc: 31
kind: source
priority: 1
target: sip
subsystem: sip.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [metrics, prometheus]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java]]"
---
## Purpose

`JigasiMetricsContainer` is the one Prometheus registry for the whole jigasi process. It is a 30-line singleton over the upstream `jitsi-metrics` `MetricsContainer` library class (jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java:23-31).

## In the system

`Statistics` registers every jigasi counter and gauge on `INSTANCE` at class-init time (jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java:211-398). `MetricsHandler` renders `INSTANCE.getMetrics(...)` for the `/metrics` HTTP endpoint (jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java:37-41). The servlet is mounted by `AbstractJettyBundleActivator` at `/metrics` on every jigasi Jetty instance (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java:299-301).

## Behavior notes

1. Single instance, created once, bound to Prometheus `CollectorRegistry.defaultRegistry` with namespace prefix `jitsi_jigasi` (JigasiMetricsContainer.java:25-30).
2. Metric creation goes through inherited `registerCounter`, `registerLongGauge`, `registerDoubleGauge`, `registerBooleanMetric`; names land in the Prometheus text format with the `jitsi_jigasi_` prefix (Statistics.java:211-398; library behavior `unverified` — `org.jitsi.metrics` is an external artifact, not in `reference/`).
3. `getMetrics(mediaTypes)` returns the rendered text plus a content type chosen by quality value; the exact negotiation is library behavior, `unverified` (MetricsHandler.java:39-41).

## Rust design

One `sip::metrics::Metrics` struct held in an `once_cell::sync::Lazy` global, wrapping the `metrics` crate with the `metrics-exporter-prometheus` exporter. Keep the metric names and the `jitsi_jigasi_` prefix exactly (fact 1) because scrape dashboards and docker-jitsi-meet alarms key on them. Gauge set/get becomes `metrics::gauge!`; counters become `metrics::counter!`. Boolean gauges stay numeric 0/1 to match the upstream Prometheus output (`unverified` exact boolean rendering; confirm against a live jigasi scrape before the M-gate).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10#5): this file only constructs a registry once. Scrape-driven work happens in `MetricsHandler`; process-wide metric mutation is one atomic per event. |

## Tests and fixtures

No upstream test exists for this class (`src/test` has no metrics test). Decision `port` still holds: it is a data holder ported as part of the `Statistics` port; acceptance is that the exported Prometheus names equal the upstream `jitsi_jigasi_*` set. Capture one live `/metrics` scrape as fixture `sip/metrics/` before writing the exporter tests.

## Open questions

1. The `jitsi-metrics` `MetricsContainer.getMetrics` content negotiation order (ascending vs descending q) is `unverified`. Resolve with one live scrape using `Accept: text/plain;q=0.5, application/openmetrics-text` before porting `MetricsHandler`. blocked: needs live capture or deployment survey — not statically answerable

## 