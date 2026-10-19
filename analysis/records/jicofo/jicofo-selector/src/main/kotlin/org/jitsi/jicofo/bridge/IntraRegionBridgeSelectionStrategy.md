---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/IntraRegionBridgeSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/IntraRegionBridgeSelectionStrategy.kt
lang: kt
loc: 47
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt]]"
---

## Purpose

`IntraRegionBridgeSelectionStrategy` keeps a conference in one region and adds a second bridge only for load balancing, not geography (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/IntraRegionBridgeSelectionStrategy.kt:18-22).

## In the system

Instantiated only by configuration (`jicofo.bridge.selection-strategy = IntraRegionBridgeSelectionStrategy`); it is not the default. The upstream config comment warns it "hasn't been tested much; use RegionBasedBridgeSelectionStrategy unless there's a reason not to" (jicofo:jicofo-selector/src/main/resources/reference.conf:44-46). Called through the base-class `select` template (see [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]] record).

## Behavior notes

1. Empty bridge list returns null (IntraRegionBridgeSelectionStrategy.kt:29-31).
2. Initial selection (no conference bridges): a not-overloaded bridge in the participant's region, else the global least-loaded bridge regardless of region (IntraRegionBridgeSelectionStrategy.kt:32-36).
3. With conference bridges, the conference region is fixed to the first conference bridge's region; the fallback chain is: not-loaded already-in-conference in that region, then not-loaded in that region, then least-loaded already-in-conference in that region (IntraRegionBridgeSelectionStrategy.kt:37-46).
4. The final fallback may return an overloaded bridge, because `leastLoadedAlreadyInConferenceInRegion` does not filter overload (fact 3; BridgeSelectionStrategy.kt:203-216).

## Rust design

One struct implementing the `BridgeSelectionStrategy` trait; `do_select` is a direct transcription of the three fallback chains using the shared trait helpers. No state. Registered by the name `IntraRegionBridgeSelectionStrategy` in the config registry (BridgeConfig record).

## Performance opportunities

None applies: three linear scans over a small ordered list per join (docs/10-performance-playbook.md#5 items 1-5); cost is negligible and identical to the base-class helpers.

## Tests and fixtures

Port the `IntraRegionBridgeSelectionStrategy` context in `MaxParticipantsPerIntervalTest.kt` (lines 92-93) and the shared strategy tests. No fixtures.

## Open questions

none
