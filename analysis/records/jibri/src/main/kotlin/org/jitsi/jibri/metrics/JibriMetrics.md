---
id: jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt
lang: kt
loc: 188
kind: source
priority: 1
target: recorder
subsystem: recorder.metrics
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [prometheus, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-metrics/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsDEvents.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/java/org/jitsi/jibri/RecordingSinkType.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
---

## Purpose

The metrics surface of jibri. It counts session lifecycle events, XMPP connection events, and publishes two health gauges. Counters register in the shared `JibriMetricsContainer` (Prometheus) and, when enabled, increment StatsD counters. Metric names are parity-critical: they are what `/metrics` and the StatsD backend see.

## In the system

`JibriManager` owns one instance and feeds session events: `badRequest` (JibriManager.kt:147), `requestWhileBusy` (JibriManager.kt:161), `start` per sink type (JibriManager.kt:199, 224, 247), `error` (JibriManager.kt:270), `stop` (JibriManager.kt:323). `XmppApi` feeds the xmpp* events with per-client tags (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:88-125). `Main` wires `updateStatus` to every `JibriStatus` change (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:83-85). The two services also create instances for `tileSizeMismatch` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt:105; FileRecordingJibriService.kt:126).

## Behavior notes

1. Prometheus counters, exact names (registered with namespace `jitsi_jibri`, see [jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetricsContainer.kt]) and descriptions (JibriMetrics.kt:121-180): `sessions_started`, `sessions_stopped`, `errors`, `busy` (requests received while busy), `bad_requests`, `tile_size_mismatches`, `xmpp_connected`, `xmpp_reconnecting`, `xmpp_reconnection_failed`, `xmpp_ping_failed`, `xmpp_closed`, `xmpp_closed_on_error`, `stopped_on_xmpp_closed`.
2. Prometheus gauges, boolean-valued (JibriMetrics.kt:173-180): `healthy` and `recording`.
3. StatsD aspects and tags (constants in [jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsDEvents.kt]): each lifecycle method increments both a Prometheus counter and a StatsD counter named after the aspect (`start`, `stop`, `busy`, `error`, `bad-request`, `tile-size-mismatch`, and the `xmpp-*` names), with a service tag of `recording`, `live_stream`, or `sip_gateway` derived from `RecordingSinkType` (JibriMetrics.kt:46-113, 184-188).
4. The StatsD client uses prefix `jibri` and is created only when `StatsConfig.enableStatsD` is true; all methods are no-ops on StatsD when disabled (JibriMetrics.kt:29-44).
5. Prometheus registration is unconditional: counters always exist and `/metrics` serves them when `StatsConfig.enablePrometheus` is on (HttpApi.kt:141-149).
6. `updateStatus` sets `healthy` from `status.health.healthStatus == HEALTHY` and `recording` from `status.busyStatus == BUSY` (JibriMetrics.kt:115-118).
7. Multiple `JibriMetrics` instances exist (one in `JibriManager`, one per service), but the counters are companion-object singletons in `JibriMetricsContainer`, so counts aggregate process-wide (JibriMetrics.kt:121-181).
8. Every StatsD increment logs at debug level first (JibriMetrics.kt:39-44).

## Rust design

- A `JibriMetrics` struct holding `prometheus::Counter` and `IntGauge` handles registered in one `Registry` under the `jitsi_jibri` prefix, with the exact names of fact 1-2. One instance, global to the recorder process, replaces the multi-instance pattern (fact 7) — counts already aggregate, so a single owner changes nothing observable.
- A StatsD sink behind a trait: when enabled, sends `<prefix>:<aspect>|c|#<tag>` style lines over UDP with prefix `jibri`; when disabled, a no-op. Aspect and tag constants port verbatim from StatsDEvents.
- `update_status(status: &JibriStatus)` ports fact 6. Methods stay fire-and-forget, never blocking the caller.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist: counters are atomic increments; StatsD sends are non-blocking UDP upstream (JibriMetrics.kt:30) and move to a background channel in the port; event rate is per session and per XMPP connection event, not per frame. Keep the debug log behind a lazy check (fact 8) as a coding rule, not an accepted optimization.

## Tests and fixtures

Reason tests_to_port is empty: no upstream unit test targets this file. Acceptance checks: `/metrics` output contains all 15 metric names of facts 1-2 with the `jitsi_jibri` prefix; a captured StatsD stream shows aspect names and tags of fact 3. Fixtures (`jibri-metrics/`): one golden `/metrics` body and one captured StatsD line set for a start/stop cycle.

## Open questions

none
