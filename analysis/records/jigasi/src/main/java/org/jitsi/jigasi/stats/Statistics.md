---
id: jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/stats/Statistics.java
lang: java
loc: 916
kind: source
priority: 1
target: sip
subsystem: sip.stats
status: done
decision: port
risk: high
requirements: [R-fc-006]
touchpoints: ["colibri-stats@http://jitsi.org/protocol/colibri"]
rust_crates: [prometheus, serde_json, tokio, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["jigasi-stats/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/AbstractVersionActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/version/CurrentVersionImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

`Statistics` is jigasi's whole stats surface. It owns the metric registry behind the `/about/stats` JSON endpoint and the `ColibriStatsExtension` presence block that jigasi publishes to its call-control brewery room so jicofo can pick a healthy instance. Metric names are parity-critical: jicofo's selection logic and dashboards read them verbatim.

## In the system

`HandlerImpl` serves `GET /about/stats` into `Statistics.sendJSON` and returns 503 when no gateway is registered (jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java:117-121, 250-258, 314-327). `MetricsHandler` refreshes metrics for the Prometheus scrape (jigasi:src/main/java/org/jitsi/jigasi/rest/MetricsHandler.java:37). `JigasiBundleActivator` republishes brewery presence after gateway changes (jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java:384). Counters come from lifecycle events in `JvbConference` (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:821, 1325, 1657, 2847), `SipGatewaySession` (jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java:593, 1486-1491, 1782), the REST call-completion hook (jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java:337-340), and the transcription stack (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:496, 535, 541; GoogleCloudTranscriptionService.java:574-586; Participant.java:677-686).

## Behavior notes

1. Counters registered on class load in `JigasiMetricsContainer.INSTANCE`, with exact JSON names as constants (Statistics.java:66-206, 211-384): `total_count_dropped_media`, `total_calls_with_connection_failed`, `total_calls_with_sip_call_waiting`, `total_calls_with_sip_call_reconnected`, `total_calls_with_jvb_migrate`, `total_calls_jvb_no_media`, `total_calls_no_heartbeat_response`, `total_transcriber_started`, `total_transcriber_stopped`, `total_transcriber_failed`, `total_transcriber_g_minutes`, `total_transcriber_ggl_millis`, `total_transcriber_oci_millis`, `total_transcriber_wsp_millis`, `total_transcriber_vsk_millis`, `total_transcriber_g_requests`, `total_transcriber_connection_errors`, `total_transcriber_connection_retries`, `total_transcriber_no_result_errors` (note the upstream typo `no_resul`), `total_transcriber_send_errors`, `total_transcriber_session_creation_errors`, plus colibri-shared names `total_participants`, `total_conferences_completed`, `total_calls_with_dropped_media`, `total_conference_seconds` whose string values come from [jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java] (ColibriStatsExtension.java:288-378).
2. Gauges: `threads`, `graceful_shutdown` (boolean), `conferences`, `participants`, `stress_level` (double), all registered as colibri-shared or local names (Statistics.java:386-400; ColibriStatsExtension.java:70, 161, 213, 235, 242).
3. `/about/stats` response body, built fresh per request under a static lock (Statistics.java:434-484): everything from `updateMetrics` plus `getSessionStats` (`conferences`, `participants`, `stress_level`, `conference_sizes`), all counters of fact 1, and `current_timestamp` formatted `"yyyy-MM-dd HH:mm:ss.SSS"` in UTC, not epoch millis despite the helper name (Statistics.java:408-412, 447-448, 576-579).
4. `updateMetrics` recomputes live state: thread count from the JVM MXBean, shutdown flag, and per-gateway session walks where a session counts only with a joined MUC room, endpoints are `membersCount - 1` to exclude the focus, and `stress_level = conferences / threshold` (Statistics.java:486-517).
5. `conference_sizes` is 22 buckets indexed by endpoint count, capped at the last bucket for 21+ endpoints, computed per request (Statistics.java:417, 525-570).
6. The stress threshold is config `org.jitsi.jigasi.CONFERENCES_THRESHOLD`, default 100 (Statistics.java:185-206).
7. Brewery presence stats block per XMPP provider (Statistics.java:830-908): `conferences`, `participants`, `graceful_shutdown`, `stress_level`, `region` only when configured, `version`, and capability flags `supports_transcription` and `supports_sip` set true per registered gateway type (Statistics.java:886-904).
8. The presence filter admits only registered, non-anonymous-auth Jabber providers with the call-control MUC room property set (Statistics.java:832-845), and the send runs on a fixed 3-thread pool so a blocked room cannot stall the others (Statistics.java:425, 906-908).
9. The increment/add helpers are the only write API; every caller listed under "In the system" goes through them (Statistics.java:585-786). Multiple static metric fields exist per process and aggregate globally, like jibri's pattern.

## Rust design

One global `jigasi::stats` registry in the `sip` crate: `prometheus::Counter`/`IntGauge`/`FloatGauge` handles with the exact names of facts 1-2, plus a typed snapshot struct `StatsSnapshot { conferences, participants, stress_level, conference_sizes: [u32; 22], threads, shutdown }` rebuilt on demand by a `snapshot()` that walks gateway registries — the port of `updateMetrics` without the JVM MXBean (threads becomes `tokio::runtime::Handle::metrics().num_alive_tasks()` or an OS thread count via `procfs`).

`/about/stats` renders the snapshot with `serde_json`, preserving fact 3's key set and the UTC string timestamp format byte-for-byte; this endpoint is what external monitoring scrapes, so the format is the contract. The brewery block of fact 7 is a `protocol`-crate serializer over `ColibriStatsExtension` with the same stat order. The 3-thread pool of fact 8 becomes a fire-and-forget `tokio::spawn` per provider; the static lock of fact 3 becomes per-registry atomics, so scrapes never serialize behind session walks.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serve `/about/stats` from atomics without the class-level lock | Concurrent scrapes never queue; no lock handoff to session walks | low | Checklist item 3: upstream holds one `static synchronized` lock across the whole request, including MUC member counts (fact 3); two overlapping scrapes serialize |
| Compute snapshots on demand, not per counter write | Counter writes stay O(1); the O(sessions) walk happens only on scrape | low | Checklist item 5: upstream already does this and it is right; keep it, but the walk reads a registry, not OSGi service lookups |

Checklist (docs/10#5): 1. allocations: one response object per scrape; bounded. 2. copies: one JSON serialize per scrape. 3. locks: the class lock of fact 3 is the only one and the table removes it. 4. syscalls: none; MXBean counts are cheap. 5. at 10x: 10x conferences means the per-scrape session walk grows linearly; with 150 sessions it is still sub-millisecond, so caching is not justified. 6. techniques: none from docs/10 sections 2-4; stats are control-plane.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`jigasi-stats/`, risk gate): one golden `/about/stats` JSON body captured from a stock jigasi with one SIP session, pinning every key of facts 1-3 including the timestamp format, and one brewery presence sample with the stats block of fact 7. Port-level tests: endpoint-count bucketing at 0, 1, 21, 22 (fact 5), stress computation with a custom threshold (fact 6), focus exclusion (fact 4), capability flags (fact 7).

## Open questions

1. The Prometheus exposition prefix lives in the `jitsi-metrics` library, which is not under `reference/`; the prometheus-side names are `unverified`. Resolve by scraping a stock jigasi `/metrics` once and freezing the names in the fixture. blocked: scraping a stock jigasi `/metrics` once and freezing the names in the fixture — not answerable statically in this pass
2. Whether jicofo consumes the brewery stats numerically (load balancing by stress_level) or just display-only; that decides how exact `stress_level`'s double formatting must be. Check jicofo's `JigasiSelector` upstream. blocked: port design decision (record the choice at implementation time)

## 