---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SplitBridgeSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SplitBridgeSelectionStrategy.kt
lang: kt
loc: 63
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleBridgeSelectionStrategy.kt]]"
---

## Purpose

A selection strategy that spreads one conference across as many bridges as possible. It always picks a bridge not yet in the conference, or the conference bridge with the fewest participants. The KDoc marks it "For testing purposes only" (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SplitBridgeSelectionStrategy.kt:22-24). It is the load-sharing counterpart of [jicofo:.../SingleBridgeSelectionStrategy.kt].

## In the system

`BridgeConfig.selectionStrategy` instantiates it by reflection (BridgeConfig.kt:78-83). `BridgeSelector.select` calls it with filtered bridges (BridgeSelector.kt:216-220). Tests use it to force multi-bridge conferences: it appears in `BridgeSelectionStrategyTest.kt` and `BridgeSelectorTest.kt` for cascade and relay scenarios. Unlike other strategies, it force-enables multi-bridge regardless of Octo config (fact 3).

## Behavior notes

1. `doSelect` prefers the first bridge in the candidate list that is not already in the conference (SplitBridgeSelectionStrategy.kt:36-38). List order is the stress-sorted order from `BridgeSelector` (Bridge.kt:380).
2. Otherwise it picks the conference bridge with the minimum `ConferenceBridgeProperties.participantCount`, restricted to bridges still present in the candidate list (SplitBridgeSelectionStrategy.kt:40-42). Ties resolve to the first in candidate-list order (`minByOrNull` keeps the first minimum).
3. `select` overrides the base: when `allowMultiBridge` is false it warns, then calls `super.select` with `allowMultiBridge = true` unconditionally (SplitBridgeSelectionStrategy.kt:45-58). This bypasses the base's early return of the existing bridge (BridgeSelectionStrategy.kt:61-64), which is what lets tests split conferences without Octo enabled.
4. Unlike the base helpers, `doSelect` here ignores the overload predicate entirely: stress, participant caps, and rate caps do not affect it (SplitBridgeSelectionStrategy.kt:31-43; contrast BridgeSelectionStrategy.kt:322-342).

## Rust design

A `SplitBridgeStrategy` unit struct implementing the `BridgeSelectionStrategy` trait ([jicofo:.../BridgeSelectionStrategy.kt] record). `do_select` reproduces facts 1-2 with an iterator `find` plus a `min_by_key` over conference bridges, keyed by participant count with list order as the tiebreak. Override `select` in the trait usage to log a warning and force the multi-bridge flag to true (fact 3); keep this override visible and documented as test-only so production configs do not pick it silently. No state, no async. Port it: conformance tests for cascades and bridges depend on its deterministic splitting.

## Performance opportunities

None applies. Per-join control-plane cost over at most n bridges (checklist item 5: negligible; used in tests more than production).

## Tests and fixtures

Port `BridgeSelectionStrategyTest.kt` and the Split cases of `BridgeSelectorTest.kt`; they rely on this strategy to construct multi-bridge cascades. No fixtures.

## Open questions

none
