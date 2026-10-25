---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java
lang: java
loc: 36
kind: source
priority: 1
target: bridge
subsystem: ops.rest
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["colibri-stats@jitsi:colibri"]
rust_crates: [axum, serde_json]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt"]
fixtures_needed: ["stats/colibri-stats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/stats/Stats.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---
## Purpose

The `GET /colibri/stats` REST handler. It returns the bridge's legacy statistics snapshot as one JSON object. The body is one line that renders `VideobridgeStatisticsShim` output (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java:30-35).

## In the system

The JAX-RS resource scanner of `rest/root/Application.java` mounts it under the REST server when the `colibri` REST API is enabled (`@EnabledByConfig(RestApis.COLIBRI)`, Stats.java:26-27; RestApis.kt enum value COLIBRI). It is the HTTP twin of the XMPP stats presence: both read the same shim, `getStatsJson` for HTTP and `getColibriStatsExtension` for XMPP (VideobridgeStatisticsShim.kt:85-99). The shim is the single source; this file only shapes the response.

## Behavior notes

1. Path is `/colibri/stats`, method GET, content type `application/json` (Stats.java:26-34).
2. Gate: the whole resource is active only when `RestApis.COLIBRI` is enabled in config (`@EnabledByConfig`, Stats.java:27). No per-request gate.
3. The response body is `VideobridgeStatisticsShim.INSTANCE.getStatsJson().toString()` (Stats.java:34). The shim emits the full legacy key set: periodic loss/bitrate/packet-rate values, total counters, OCTO counters, ICE failed/succeeded totals, MUC counts, stress, version/region, and a UTC timestamp (VideobridgeStatisticsShim.kt:104-247). Key names come from `ColibriStatsExtension` constants, so the JSON keys equal the XMPP stat names (VideobridgeStatisticsShim.kt:86-91).
4. Every value is rendered as a JSON boolean/number when the type matches, else as a string (`else -> put(k, v.toString())`) (VideobridgeStatisticsShim.kt:85-98).
5. `getStats()` takes `Metrics.lock` for the whole snapshot (VideobridgeStatisticsShim.kt:136). This handler pays that lock per request.
6. This endpoint exposes ICE aggregate counters (`total_ice_failed`, `total_ice_succeeded`, `total_ice_succeeded_relayed`) but not the `IceStatistics` RTT histograms; those surface only via `GET /debug/stats/jvb/ice-stats` (Stats.java:34; VideobridgeStatisticsShim.kt:212-214; rest/root/debug/Debug.java:398-400). This answers the open question in the IceStatistics record.

## Rust design

One `axum` GET route `/colibri/stats` in the bridge admin server behind the same `colibri` config flag (R-xs-001). The handler calls the stats snapshot function shared with the XMPP stats publisher and serializes with `serde_json` into `serde_json::Value` so key order stays upstream's insertion order (use `preserve_order` feature). Replace the Java-wide `Metrics.lock` with an atomics read: every counter in the shim already is an atomic upstream, so a lock-free snapshot gives a consistent-enough point-in-time view; keep the timestamp format `yyyy-MM-dd HH:mm:ss.SSS` UTC byte-for-byte because tools parse it.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this is an ops endpoint, not a data path. 1. Allocations: one JSON tree per request, unavoidable for the contract. 2. Copies: one string build. 3. Locks: upstream takes a global lock per request; the port reads atomics instead. 4. Syscalls: HTTP server cost only. 5. At 10x: polling clients multiply, but each request is O(70 keys); nothing breaks first. 6. Section 2 techniques do not apply; S6 (no serde on hot path) is moot here because the path is cold.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Lock-free atomic snapshot instead of a global metrics lock per request | No global lock ping-pong between XMPP stats, Prometheus, and REST pollers | low | Checklist item 3: all values are atomics upstream already; the lock defends nothing that matters (docs/10#2 S3) |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/colibri/stats/StatsTest.kt` (fetches `/colibri/stats` and checks a 200 with a body). Before the port passes, capture a fixture: one real `/colibri/stats` response body saved as `stats/colibri-stats.json`, so the Rust serializer proves key-name parity (risk: low, but the fixture is the parity gate).

## Open questions

1. Whether clients poll this endpoint or only jicofo reads the XMPP variant. Resolve with a jicofo/Bridge.xmpp-stats grep; it changes nothing in the port shape. resolved: jicofo reads the XMPP variant (ColibriStatsExtension over the brewery MUC, per the jicofo Smack/JigasiDetector records); no stock client polls the REST stats — the endpoint shape still ships for ops parity
