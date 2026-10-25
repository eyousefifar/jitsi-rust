---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/prometheus/Prometheus.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/prometheus/Prometheus.java
lang: java
loc: 69
kind: source
priority: 1
target: bridge
subsystem: rest.metrics
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["Prometheus exposition formats"]
rust_crates: [axum, prometheus]
perf_items: 1
tests_to_port: []
fixtures_needed: ["metrics/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/Application.java]]"
---
## Purpose

The `GET /metrics` endpoint. It serves bridge metrics in Prometheus text format (`text/plain; version=0.0.4`), OpenMetrics, or JSON depending on the `Accept` header, delegating rendering to jicoco's `MetricsContainer` (Prometheus.java:28-37, 56-68).

## In the system

Registered by `Application` when `RestApis.PROMETHEUS` is enabled, wired to the bridge-wide `VideobridgeMetricsContainer` singleton (Application.java:62-65). All metric families come from `VideobridgeMetrics` and friends; this class only negotiates the format (41-45 sort accepted media types by `q` value, descending).

## Behavior notes

1. `GET /metrics` splits the `Accept` header on commas, parses each media type, sorts by `q` (missing q means 1.0), and hands the ordered type list to `metricsContainer.getMetrics` (Prometheus.java:56-68). The container picks the best format and returns (body, contentType).
2. Default response is the 0.0.4 text format; JSON requires an explicit `Accept: application/json` (javadoc, Prometheus.java:28-33).

## Rust design

Use the `prometheus` crate's text encoder behind a small axum handler with the same content negotiation: parse `Accept`, prefer `application/openmetrics-text`, then `text/plain` 0.0.4, then JSON if explicitly asked. The metric registry is the one built for `VideobridgeMetrics` (recorded separately). Decision: `port` the endpoint, `replace` the container.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Render the exposition body lazily per scrape into a reused buffer; never on a timer | Zero cost between scrapes; one serialization per scrape | low | Checklist 1: scrapes are rare (15 s typical); pre-rendering would waste memory, on-demand is already optimal |

## Tests and fixtures

No upstream unit test for the endpoint itself (`unverified`). Rust test: register two counters, scrape with `text/plain` and `application/json` Accept headers, compare against fixtures captured from a stock JVB (`metrics/prometheus.txt`, `metrics/prometheus.json`) for key-name parity — metric names are a de-facto wire format operators depend on.

## Open questions

1. Exact OpenMetrics vs 0.0.4 selection logic lives in jicoco's `MetricsContainer`, which is not under `reference/`. Resolve by adding jicoco to `reference/` or capturing both response types as fixtures. blocked: jicoco MetricsContainer is not under reference/ (missing clone) — resolve by cloning jicoco or capturing both exposition formats
