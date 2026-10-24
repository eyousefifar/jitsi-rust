---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt
lang: kt
loc: 364
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: medium
requirements: [R-fc-005, R-fc-006]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/IntraRegionBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SplitBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt]]"
---
## Purpose

`BridgeSelectionStrategy` is the abstract base for every bridge-selection algorithm. It owns the shared `select` template method and a library of reusable lookup helpers (not-loaded, in-conference, in-region, in-region-group, least-loaded), plus the per-conference overload rules (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt:22-25).

## In the system

`BridgeSelector` constructs the configured strategy from `BridgeConfig.selectionStrategy` and calls `select` at the end of `selectBridge`, with `allowMultiBridge = OctoConfig.enabled` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:54-57, 216-221). The caller passes `bridges` pre-sorted by load and pre-filtered (BridgeSelector.kt:180-214). Subclasses live in the same package: `SingleBridgeSelectionStrategy` (default), `SplitBridgeSelectionStrategy`, `RegionBasedBridgeSelectionStrategy`, `IntraRegionBridgeSelectionStrategy`, `VisitorSelectionStrategy` (reference.conf:39-51).

## Behavior notes

1. `select` first logs rate-limited bridges, then branches: empty `conferenceBridges` -> initial selection via abstract `doSelect`; non-empty -> take the existing bridge, and if `!allowMultiBridge` or that bridge has no `relayId`, return it unchanged (no new bridge without Octo relays); otherwise `doSelect` (BridgeSelectionStrategy.kt:39-76).
2. All helpers assume `bridges` is ordered by load (comment at lines 82-84) and use `firstOrNull`, so "least loaded" means first match in the given order (e.g. `leastLoaded`, lines 286-296).
3. The `notLoaded*` helpers filter by the per-conference overload predicate; the `leastLoaded*` helpers do not, so they act as fallbacks that may return an overloaded bridge (lines 91-105 vs 203-216).
4. Region-exact helpers match `it.region == desiredRegion`; a null `desiredRegion` yields no match. Region-group helpers use `config.getRegionGroup(desiredRegion).contains(it.region)`; a null region group is empty, so again no match (BridgeSelectionStrategy.kt:97-105, 113-122, 148-161; BridgeConfig.kt:171-172).
5. The per-conference overload predicate combines three checks: bridge stress overload, `max-bridge-participants` reached in this conference, and `max-bridge-participants-per-interval` recently added in this conference. The last two apply per conference only and never change bridge sorting for other conferences (BridgeSelectionStrategy.kt:322-342).
6. `logRateLimitedBridges` increments `bridge_selection_rate_limited` and logs when any conference bridge hit the per-interval limit (BridgeSelectionStrategy.kt:348-363).
7. `logSelection` captures `Thread.currentThread().stackTrace[2].methodName` on every successful helper call, before the lazy debug-lambda gate (BridgeSelectionStrategy.kt:124-136).
8. `select` logs the chosen bridge with its reported stress, or a warning on failure, for both initial and subsequent selections (BridgeSelectionStrategy.kt:48-57, 66-74).

## Rust design

A `BridgeSelectionStrategy` trait with a final `select` method (template method pattern) and an abstract `do_select`. Helper lookups become trait methods returning `Option<&Arc<Bridge>>`, implemented as chained iterators over the load-ordered slice plus a `contains` check against the conference map — no intermediate collections. `ConferenceBridgeProperties` and `ParticipantProperties` become small structs (see [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]] record). The strategy stays synchronous and lock-free: it reads `Arc<Bridge>` snapshots owned by the selector actor. Replace the stack-trace method name (fact 7) with a static `&'static str` per call site; behavior (log content) is preserved.

Strategy instantiation by name moves to the config loader (see BridgeConfig record); each strategy is a plain type registered by name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the per-selection `Thread.currentThread().stackTrace` capture; pass the helper name as a constant | Removes a stack-walk allocation per selection | low | docs/10-performance-playbook.md#5 item 1: per-join allocation; gate M5 join storm multiplies it |
| Implement helpers as single-pass iterators (no `filterNot` + `intersect` + `firstOrNull` intermediate collections) | Zero per-selection collection allocations in the strategy | low | docs/10 §5 item 1-2: selection runs on every join; Rust iterators make the fused pass free |

Checklist items 3-4: no locks or syscalls here; the caller holds the selector lock. Item 5: at 10x scale the bridge list stays small; strategy cost is linear in bridges per join. No S1-S9 technique applies.

## Tests and fixtures

Port `BridgeSelectionStrategyTest.kt` (helper semantics), `MaxParticipantsPerIntervalTest.kt` (per-conference rate limiting, including the `IntraRegionBridgeSelectionStrategy` context at lines 92-93), and `RegionBasedSelectionTest.kt` (region/region-group matching). No wire fixtures; these are pure logic tests over fake `Bridge` instances.

## Open questions

1. Whether `VisitorSelectionStrategy` composes two configured sub-strategies with any extra filtering beyond delegation. Resolve when porting that file. Currently unverified. resolved: the VisitorSelectionStrategy record is in the corpus — resolve there (corpus complete)
