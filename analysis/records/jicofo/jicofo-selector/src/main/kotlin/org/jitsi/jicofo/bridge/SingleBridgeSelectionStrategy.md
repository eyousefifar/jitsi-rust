---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleBridgeSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleBridgeSelectionStrategy.kt
lang: kt
loc: 57
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt]]"
---

## Purpose

The default bridge selection strategy. It keeps every participant of a conference on one bridge (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleBridgeSelectionStrategy.kt:21-25). The shipped default is `selection-strategy = SingleBridgeSelectionStrategy` (jicofo-selector/src/main/resources/reference.conf:51; docs/03-control-plane.md#2.1 fact 5).

## In the system

`BridgeConfig.selectionStrategy` instantiates it by reflection from config (BridgeConfig.kt:78-83). `BridgeSelector.select` invokes it after version/drain/shutdown filtering (BridgeSelector.kt:216-220). The base-class `select` short-circuits before `doSelect` in the common steady state: when the conference already has a bridge and multi-bridge is not allowed or the existing bridge has no relayId, the existing bridge is returned directly (BridgeSelectionStrategy.kt:59-64). So this `doSelect` body mainly serves the initial pick.

## Behavior notes

1. Empty conference: pick `leastLoadedInRegion` restricted to the participant's own region (not the strategy's local region), then fall back to the global least loaded (SingleBridgeSelectionStrategy.kt:36-38). Least loaded = first of the stress-sorted input list (BridgeSelectionStrategy.kt:241-253, 286-296).
2. Conference with more than one bridge is an error: log `error` and return null (SingleBridgeSelectionStrategy.kt:39-42). This is defensive; the base `select` only reaches `doSelect` with a multi-bridge conference when Octo is enabled and the existing bridge has a relayId (BridgeSelectionStrategy.kt:61-64).
3. Conference with exactly one bridge: return it if operational; otherwise log `error` and return null (SingleBridgeSelectionStrategy.kt:43-48). A failed selection surfaces to the caller as a failed allocation.

## Rust design

A `SingleBridgeStrategy` unit struct implementing the shared `BridgeSelectionStrategy` trait ([jicofo:.../BridgeSelectionStrategy.kt] record). `do_select` reproduces facts 1-3: initial pick via the trait's `least_loaded_in_region` then `least_loaded` helpers; steady state returns the conference's single bridge when operational. The two error logs become `tracing::error!` with the same semantic content (bridge count; non-operational bridge identity). Keep the null (`None`) return contract: the manager maps a failed selection to `BridgeSelectionFailedException` behavior ([jicofo:.../colibri/ColibriV2SessionManager.kt]). No state, no async.

## Performance opportunities

None applies. This is control-plane logic that runs once per participant join and touches at most a map lookup (checklist item 5: nothing here costs anything at 10x scale; the IQ round-trip dominates).

## Tests and fixtures

Port `BridgeSelectionStrategyTest.kt` and the SingleBridge cases of `BridgeSelectorTest.kt`. No fixtures: in-memory bridge objects only.

## Open questions

none
