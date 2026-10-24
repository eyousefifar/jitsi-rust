---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt
lang: kt
loc: 38
kind: source
priority: 2
target: focus
subsystem: focus.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [metrics, metrics-exporter-prometheus, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/GlobalMetrics.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/IceRestartMetrics.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt]]"
---
## Purpose

The focus's metrics root. It extends `MetricsContainer` with the Prometheus namespace `jitsi_jicofo` and owns the single `MetricsUpdater` that periodically publishes all registered metrics (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt:27-28).

## In the system

Eager singleton via the companion `instance` (JicofoMetricsContainer.kt:35-36). Every metric holder in the codebase registers against it: `GlobalMetrics`, `IceRestartMetrics`, `JingleStats`, `ConferenceMetrics`, `JibriStats`, `JibriDetectorMetrics`, `JigasiDetector`, `LoadRedistributor`, `JicofoHealthChecker`, and the ktor `Application` (grep of `JicofoMetricsContainer`). `FocusManager` imports it as `metricsContainer` and hangs its periodic stats scan off the updater (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:40, 75-77).

## Behavior notes

1. The class is a private-constructor singleton; construction happens once at class load (JicofoMetricsContainer.kt:27, 35-36).
2. The `MetricsUpdater` runs on `TaskPools.scheduledPool`, so all periodic metric publishing shares the focus's 3-thread scheduled pool (JicofoMetricsContainer.kt:28; jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt:39-42).
3. The publish interval is config `jicofo.metrics.update-interval` (JicofoMetricsContainer.kt:31-33).

## Rust design

One `metrics` registry with a Prometheus exporter bound at startup (docs/07 names `metrics`/`metrics-exporter-prometheus`). The `MetricsUpdater` becomes one `tokio::spawn`ed `interval` task that gathers and exports. The eager-singleton pattern disappears: the registry lives in the focus server's application state (docs/07, apps/). Config key `jicofo.metrics.update-interval` keeps its name and meaning.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Startup-only construction plus one periodic task; nothing here runs per message (docs/10-performance-playbook.md#5 item 4). |

## Tests and fixtures

`tests_to_port` is empty: the file only wires a registry and a timer; upstream has no test for it. Acceptance is indirect — the metric values of its users (`ConferenceMetrics`, `JibriStats`) must appear at the exporter with the `jitsi_jicofo` prefix. decision: port stands with this written reason.

## Open questions

1. Which Prometheus exposition endpoint upstream uses (the ktor route) and its exact path/shape — resolve when the ktor `Application.kt` record is written. resolved: the ktor Application record documents the metrics route (corpus complete)
