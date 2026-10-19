---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt
lang: kt
loc: 33
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-005, R-fc-006]
touchpoints: []
rust_crates: [prometheus]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
---

## Purpose

`BridgeMetrics` registers the Prometheus metrics for the bridge-selection subsystem on a shared companion object (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt:3-33). Every metric is labeled by the bridge resource string (`jvb`), except the rate-limit counter.

## In the system

`Bridge` updates all five metrics: `bridge_restart_requests_total`, `bridge_endpoints`, `bridge_failing_ice`, `bridge_endpoints_moved`, and removes per-bridge label series on `markRemoved` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt:250, 256, 262, 271-274, 279, 286). `BridgeSelectionStrategy` increments `bridge_selection_rate_limited` (BridgeSelectionStrategy.kt:348-355). The container is the process-wide `JicofoMetricsContainer` (BridgeMetrics.kt:3).

## Behavior notes

1. Registered series: `bridge_restart_requests_total` (counter), `bridge_endpoints` (long gauge), `bridge_failing_ice` (boolean gauge), `bridge_endpoints_moved` (counter), all with label `jvb`; plus `bridge_selection_rate_limited` (counter, no label). Help strings document each (BridgeMetrics.kt:6-31).
2. `bridge_endpoints_moved` counts endpoints moved by automatic load redistribution (LoadRedistributor call at jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt:87).
3. Label removal on bridge removal prevents unbounded series growth; `markRemoved` guards it with a compare-and-set so it runs once (Bridge.kt:269-276).

## Rust design

Port as a `prometheus` registry module in the `focus` crate: the same five metric families, the same names and label key, registered once at startup. Per-bridge series are created lazily on first update and removed when a bridge is marked removed, preserving fact 3. Help text is operator-visible; copy it verbatim.

## Performance opportunities

None applies: metrics update once per endpoint add/remove or per metrics tick, not per packet or per message. Checklist items 1-5: no data path; cost at 10x scale is linear in bridge count and stays negligible.

## Tests and fixtures

No upstream test targets this file directly. Coverage comes from the ported `BridgeTest`/`BridgeSelectorTest` asserting metric values after add/remove cycles. No fixtures.

## Open questions

none
