---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/GlobalMetrics.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/GlobalMetrics.kt
lang: kt
loc: 40
kind: source
priority: 2
target: focus
subsystem: focus.metrics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [metrics, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---

## Purpose

Process-global gauges and counters: the JVM thread count gauge `threads` and the `xmpp_disconnects` counter (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/GlobalMetrics.kt:25-34).

## In the system

Registered on the `JicofoMetricsContainer` singleton (namespace `jitsi_jicofo`, per that record). `XmppProvider` increments `xmpp_disconnects` on each connection drop (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:157, 163). `JicofoServices` registers `GlobalMetrics.update()` as a periodic metrics task and exports `threads` in the stats snapshot (jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:161-162, 219).

## Behavior notes

1. `threadCount` is a long gauge named `threads` with the description "The current number of JVM threads" (GlobalMetrics.kt:25-29).
2. `xmppDisconnects` is a counter named `xmpp_disconnects` (GlobalMetrics.kt:31-34).
3. `update()` refreshes the gauge from `ManagementFactory.getThreadMXBean().threadCount` (GlobalMetrics.kt:36-38); only the gauge needs the periodic task, the counter updates itself on events.

## Rust design

Two `metrics` crate instruments in the focus crate: gauge `threads`, counter `xmpp_disconnects`, exported under the `jitsi_jicofo` namespace by the Prometheus exporter (docs/07 telemetry row). The JVM thread count becomes the OS thread count of the process (read `/proc/self/status` Threads or use the runtime's worker count plus known pools); refresh it on the same periodic task the metrics container record defines. Keep the metric names identical for dashboard parity.

## Performance opportunities

none applies. One gauge refresh per metrics interval; two counters on rare events (connection drops).

## Tests and fixtures

`tests_to_port` is empty: no upstream test exists for this file. Acceptance is metric-name parity in the Prometheus output of the focus crate; assert names in a Rust unit test of the metrics module. decision: port is trivial and covered by that test.

## Open questions

none.
