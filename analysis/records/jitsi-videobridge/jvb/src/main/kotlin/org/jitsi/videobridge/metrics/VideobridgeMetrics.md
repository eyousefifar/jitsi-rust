---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt
lang: kt
loc: 367
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: port
risk: medium
requirements: [R-mx-010]
touchpoints: [prometheus-metrics, colibri-stats]
rust_crates: [metrics]
perf_items: 1
tests_to_port: []
fixtures_needed: ["metrics/colibri-stats-snapshot.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VideobridgeConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
---

## Purpose

The static registry of bridge-wide counters and gauges. These names are the `/metrics` (Prometheus) and `/colibri/stats` parity surface (R-mx-010); every dashboards-and-jicofo-visible number originates here.

## In the system

All metrics register on the `VideobridgeMetricsContainer.instance` singleton (imported at VideobridgeMetrics.kt:22). Increments happen from across the codebase (Videobridge.java, Conference.java, Endpoint.kt, relays, websockets). `VideobridgeStatisticsShim` reads the gauges and counters to build the legacy `ColibriStatsExtension` and the `/colibri/stats` JSON (VideobridgeStatisticsShim.kt:87-136). `drain_mode` is seeded from `VideobridgeConfig.initialDrainMode` (VideobridgeMetrics.kt:33-37); `region` info comes from `RelayConfig.config.region` (VideobridgeMetrics.kt:345-353).

## Behavior notes

1. Every metric name below is prefixed with namespace `jitsi_jvb` by the container (VideobridgeMetricsContainer.kt:23).
2. Boolean metrics: `graceful_shutdown` (line 25-28), `shutting_down` (29-32), `drain_mode` (33-37, seeded from config).
3. Counters, lifecycle and signaling: `conferences_completed` (40-43), `conferences_created` (46-49), `data_channel_messages_received` (52-55), `data_channel_messages_sent` (58-61), `colibri_web_socket_messages_received` (64-67), `colibri_web_socket_messages_sent` (70-73), `colibri_web_socket_close_normal` (76-79), `colibri_web_socket_close_abnormal` (82-85), `colibri_web_socket_error` (88-91), `xmpp_disconnects` (328-331), `rejected_data_channels` (363-366).
4. Counters, media volume: `packets_received` (94-97), `packets_sent` (100-103), `relay_packets_received` (106-109), `relay_packets_sent` (112-115), `bytes_received` (292-295), `bytes_sent` (298-301), `relay_bytes_received` (304-307), `relay_bytes_sent` (310-313), `video_milliseconds_received` (323-326, per-SSRC duration, updated on endpoint expiration).
5. Counters, endpoints and relays: `endpoints` (118-121, total created), `visitors` (124-127), `endpoints_no_message_transport_after_delay` (130-133), `relays` (136-139), `relays_no_message_transport_after_delay` (142-145), `endpoints_ice_failed` (154-157), `endpoints_dtls_failed` (160-163), `relays_ice_failed` (166-169), `relays_dtls_failed` (172-175).
6. Counters, speaker and keyframe path: `dominant_speaker_changes` (148-151), `preemptive_keyframe_requests_sent` (184-187), `preemptive_keyframe_requests_suppressed` (190-193), `keyframes_received` (196-199), `layering_changes_received` (202-205), `keyframe_requests_dropped_by_budget` (208-212), `keyframe_requests_dropped_by_budget_api` (215-219), `keyframe_budget_waits` (222-226), `keyframe_budget_waits_api` (229-232), `keyframe_budget_wait_milliseconds_total` (235-239), `keyframe_budget_wait_api_milliseconds` (242-249, name omits `_total` so the appended `_total` lands after the unit; comment at 243-245), `keyframe_waits_completed` (252-257), `keyframe_wait_milliseconds_total` (260-265), `conference_seconds` (286-289).
7. Gauges: `stress` double (178-181), `local_endpoints` (268-271), `current_visitors` (274-277), `conferences` (280-283), `startup_time` long set once at boot (356-360).
8. Histogram: `tossed_packets_energy` with buckets 0,7,15,...,127 (17 upper bounds, step 8 after 7) (333-342).
9. Info metric `region` is registered only when a region is configured, else the handle is null (345-353; name from `ColibriStatsExtension.REGION` = "region", ColibriStatsExtension.java:192).
10. The dropped-by-budget and wait metrics are updated on endpoint/relay expiration per their descriptions (208-265), so they lag the events by one endpoint lifetime.

## Rust design

A `bridge_metrics` module with typed handles per metric, created once at startup behind a `once_cell` static. Counters/gauges map to `metrics::Counter`/`Gauge` (atomics; no lock on increment). The boolean metrics become 0/1 gauges; `region` becomes an info metric only when configured; `startup_time` is set once. The `tossed_packets_energy` histogram keeps the exact bucket bounds, because histogram bucket changes alter every scraped quantile. Names, including the `keyframe_budget_wait_api_milliseconds` naming quirk (fact 10's sibling, fact 6), must be byte-identical for the parity surface.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Lock-free atomic counters and gauges for `packets_received`/`packets_sent`/`bytes_*` increments. | Removes per-packet lock traffic; measurable at 100+ endpoints. | Low | docs/10 §5 item 3: the hot path currently pays a synchronized increment per packet in Prometheus-client atomics; Rust `metrics` crate atomics make it a single `fetch_add` with no lock. No wire impact (docs/10 principle 2). |

## Tests and fixtures

No upstream tests exist for this file (none under `jvb/src/test` for metrics). Fixture `metrics/colibri-stats-snapshot.json`: a captured `/colibri/stats` response, to assert name parity between the shim output and these registrations.

## Open questions

Which `colibri/stats` key names map to which of these metrics is the shim's job; that mapping needs the fixture above to be verified end to end.
