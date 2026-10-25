---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java
lang: java
loc: 78
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, metrics, metrics-exporter-prometheus]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/metrics/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
---
## Purpose

`MetricsHandler` serves `GET /metrics`: it refreshes the derived gauges, renders the Prometheus registry, and writes the text out (jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java:31-46). It is the Prometheus scrape endpoint mounted by `AbstractJettyBundleActivator` on every jigasi Jetty server (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java:299-301).

## In the system

Constructed fresh per server by `AbstractJettyBundleActivator.initializeServer` (AbstractJettyBundleActivator.java:301). Reads live state through `Statistics.updateMetrics()` and `JigasiMetricsContainer.INSTANCE.getMetrics(...)`.

## Behavior notes

1. Every request first calls `Statistics.updateMetrics()`, which walks all gateways and sessions to refresh the conferences, participants, and stress gauges before rendering (MetricsHandler.java:37; jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java:486-517).
2. The `Accept` header is parsed into type/subtype strings sorted by q-value; a null Accept yields an empty list (MetricsHandler.java:39-40, 48-66). The comparator sorts ascending by q (`Double.compare(q1, q2)`, MetricsHandler.java:73-75); which candidate wins is decided inside `MetricsContainer.getMetrics` — `unverified`, the class is an external jitsi-metrics artifact.
3. Defensive header handling: an `Accept` value that starts with the literal `Accept: ` gets that prefix stripped (MetricsHandler.java:55-58).
4. The response always ends with status 200; content type comes from the container (MetricsHandler.java:41-45). Exceptions propagate to the servlet container's 500.

## Rust design

A one-handler `axum` route in `sip::rest` calling the shared Prometheus exporter handle from [jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java]. The per-request `updateMetrics` refresh (fact 1) becomes a call into the stats aggregator before render, or a periodic refresh task; prefer calling it in the handler to match upstream freshness exactly. Content negotiation (fact 2) can start with `text/plain; version=0.0.4` always, since that is what Prometheus scrapes with; extend only if the fixture shows other types in use.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10#5): scrape-driven, one walk of live sessions per scrape (fact 1). At 10x it is the session walk, not this file, that scales — and 10x scrape rate is not a real deployment shape. Caching with a TTL would trade freshness for nothing observable. |

## Tests and fixtures

No upstream test. Fixture `sip/metrics/` (also the gate for the container record): one live scrape with a plain `Accept` and one with q-values, to pin the content type and the ascending-order behavior of fact 2. Port-level test: 200 + `text/plain` body contains the `jitsi_jigasi_` names.

## Open questions

1. Q-value tie-breaking inside `MetricsContainer.getMetrics` is `unverified` (fact 2). One captured scrape with `Accept: application/openmetrics-text;q=0.9, text/plain;q=1.0` resolves it. blocked: needs live capture or deployment survey — not statically answerable

## 