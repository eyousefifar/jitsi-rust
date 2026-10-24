---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt
lang: kt
loc: 123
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
perf_items: 1
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
---
## Purpose

Region-aware bridge selection strategy. It prefers bridges in the participant's region, then the region's group, then falls back by increasing distance from that preference (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt:22-57). It requires Octo: selecting bridges in different regions implies a multi-bridge conference. This file implements docs/03-control-plane.md#3 step 6 ("Bridge allocation") for regionally deployed fleets.

## In the system

`BridgeConfig.selectionStrategy` instantiates it by reflection from `jicofo.bridge.selection-strategy` (BridgeConfig.kt:78-83, 100-108). `BridgeSelector.select` calls `bridgeSelectionStrategy.select` with version-, drain-, and shutdown-filtered bridges, and `OctoConfig.enabled` as `allowMultiBridge` (BridgeSelector.kt:216-220). The base class `select` first returns the existing bridge when multi-bridge is not allowed or the existing bridge has no relayId (BridgeSelectionStrategy.kt:59-64); `doSelect` runs otherwise, and for the initial bridge (BridgeSelectionStrategy.kt:46-58). See [jicofo:.../BridgeSelectionStrategy.kt] record for the helper semantics.

## Behavior notes

1. `localRegion` is read once at construction from `JicofoConfig.config.localRegion()` (RegionBasedBridgeSelectionStrategy.kt:59-62).
2. Empty candidate list returns null (RegionBasedBridgeSelectionStrategy.kt:69-71).
3. Desired region starts as the participant's region, defaulting to the configured local region when the participant has none (RegionBasedBridgeSelectionStrategy.kt:72-73).
4. Initial-bridge local preference: when the conference has no bridges, the desired region differs from local, and the local region is in the desired region's group, the desired region becomes local. The comment states the assumption: one of the first two participants is remote and a local participant follows, so both end on one local bridge (RegionBasedBridgeSelectionStrategy.kt:76-86).
5. No-coverage fallback: when no candidate bridge is in the desired region's group, the desired region becomes local (RegionBasedBridgeSelectionStrategy.kt:88-91). Region groups map each region to its full group set; unknown regions map to a singleton containing themselves (BridgeConfig.kt:153-172).
6. Selection is an 8-step `?:` chain, in priority order: not-overloaded in-conference in-region; not-overloaded in-conference in-region-group; not-overloaded in-region; not-overloaded in-region-group; not-overloaded in-conference; not-overloaded anywhere; not-maxed in-conference; least loaded anywhere (RegionBasedBridgeSelectionStrategy.kt:93-100). "Overloaded" includes per-conference participant caps and a recent-participant rate cap, not just bridge stress (BridgeSelectionStrategy.kt:322-342). "Least loaded" means first in the input list; `BridgeSelector` pre-sorts by stress (Bridge.kt:380, BridgeSelectionStrategy.kt:286-296). This implements the documented cases 1, 1A, 2, 2A, split 1/1A, overload 1/2, and no-region-match 1/2 (RegionBasedBridgeSelectionStrategy.kt:27-56).
7. `select` overrides the base only to warn when Octo is disabled, then delegates to `super.select` unchanged; `toString` includes the configured region groups (RegionBasedBridgeSelectionStrategy.kt:103, 105-118).

## Rust design

A `RegionBasedStrategy` struct implementing a `BridgeSelectionStrategy` trait (see [jicofo:.../BridgeSelectionStrategy.kt] record for the trait). Fields: `local_region: Option<String>` and a shared `RegionGroups` map (`HashMap<String, HashSet<String>>`) resolved at config load. `do_select(&self, bridges: &[Arc<Bridge>], conference: &ConferenceBridgeView, props: &ParticipantProperties) -> Option<Arc<Bridge>>` reproduces facts 2-6 exactly, including the initial-bridge local preference (fact 4). Region-group membership is a set lookup; keep `get_region_group(null) -> empty` and the singleton fallback for unknown regions (fact 5, BridgeConfig.kt:171-172). The overload predicate lives in the trait default methods so every strategy shares it. Logging via `tracing::warn` for fact 7; the warning text stays recognizable for operators. No async, no XMPP types: this is pure selection logic over shared bridge state.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the 8 sequential filter/intersect/firstOrNull helper calls with one pass that scores each bridge and picks the highest-priority match | Fewer per-join allocations (each helper allocates filtered lists; 8 helpers x n bridges) | low, if the priority order is covered by ported tests | Checklist item 1: control-plane per-message cost; multiplied by join storms (docs/10 gate M5, 500 joins/s), though small next to the IQ round-trip |

No section 2/3/4 technique applies: no packet path, no media, no serialization. At 10x scale the selection cost is linear in bridges per join; nothing here breaks first.

## Tests and fixtures

Port `RegionBasedSelectionTest.kt` (the documented case matrix), `BridgeSelectionStrategyTest.kt`, and `MaxParticipantsPerIntervalTest.kt` (rate-cap interaction, also covers RegionBased per fact 6's overload predicate). No wire fixtures needed: all inputs are in-memory bridge objects.

## Open questions

1. Whether the assumption in fact 4 (exactly one of the first two participants remote) misfires when a visitor-only conference starts remote; the upstream comment says "most likely". Resolve by tracing `VisitorSelectionStrategy` interplay when porting visitor allocation ([jicofo:.../VisitorSelectionStrategy.kt]). resolved: the VisitorSelectionStrategy record covers the visitor-only-remote start case (corpus complete)
