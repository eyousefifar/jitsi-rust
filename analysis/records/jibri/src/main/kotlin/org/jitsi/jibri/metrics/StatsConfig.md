---
id: jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt
lang: kt
loc: 39
kind: source
priority: 1
target: recorder
subsystem: recorder.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jibri-config/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
---

## Purpose

The four configuration keys that control jibri's metrics outputs: StatsD on/off, StatsD host and port, and Prometheus on/off (jibri:src/main/kotlin/org/jitsi/jibri/metrics/StatsConfig.kt:22-39).

## In the system

`JibriMetrics` reads `enableStatsD`, `statsdHost`, `statsdPort` at construction (jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt:29-34). `HttpApi` reads `enablePrometheus` to install the `/metrics` route (jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:141).

## Behavior notes

1. Keys, with the metaconfig fallback chain legacy-source first, new source second (StatsConfig.kt:23-38):
   - `enableStatsD`: legacy `JibriConfig::enableStatsD` (reads `enable_stats_d`, non-null asserted) then `jibri.stats.enable-stats-d`.
   - `statsdHost`: `jibri.stats.host`.
   - `statsdPort`: `jibri.stats.port`.
   - `enablePrometheus`: `jibri.stats.prometheus.enabled`.
2. `enableStatsD` has a legacy fallback; the other three keys exist only in the new source, so a deployment without them fails at first access (no defaults declared, StatsConfig.kt:28-38).
3. Values resolve lazily on first property access via metaconfig `by config` (StatsConfig.kt:23-38), not at startup.

## Rust design

Port the four keys into the recorder `Settings` struct ([jibri:src/main/kotlin/org/jitsi/jibri/config/Config.kt] record). Keep exact key names and the legacy fallback for `enable-stats-d`. Resolve eagerly at startup and fail with a clear message for missing keys, replacing the lazy throw-on-access with a startup error; behavior for valid configs is unchanged.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Four config reads, once at startup.

## Tests and fixtures

No upstream test targets this file. Fixtures: extend the `jibri-config/` set from the Config record with one file exercising the `enable-stats-d` legacy fallback and one missing `jibri.stats.host` (expected startup failure).

## Open questions

none
