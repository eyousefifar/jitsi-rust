---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt
lang: kt
loc: 176
kind: test
priority: 2
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-005, R-fc-006]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
---

## Purpose

Kotest spec for `RegionBasedBridgeSelectionStrategy.select`. It pins three scenarios: plain region match, stress preference (`preferLowestStress` port), and region-preferred-over-stress (`preferRegionWhenStressIsEqual` port).

## In the system

Acceptance check named in the source record's `tests_to_port`. The strategy is constructed inside `withNewConfig("jicofo.local-region=local-region")`, so the test also pins config wiring into strategy construction (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:27-30).

## Behavior notes

1. A participant in a bridge's region gets that bridge; a participant in the local region gets the local-region bridge (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:52-53).
2. Unknown or null participant region falls back to the local-region bridge (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:56-57).
3. With no bridge of the participant's region already in the conference, selection prefers non-conference bridges; once bridges join the conference, an unknown-region participant lands on the least loaded existing conference bridge, in `allBridges` order (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:59-72).
4. Stress ordering: the participant's region bridge wins only if not overloaded; otherwise the lowest-stress bridge wins (stress values 0.1/0.3/0.8) (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:94-98).
5. Region beats small stress differences: a regional bridge at 0.3 stress still wins over a 0.25 bridge in another region once it is in the conference (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:141-150).
6. Test bridges are built with `setStats(stress, region)` only; no live state (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategyTest.kt:166-168).

## Rust design

Port as `crates/focus::bridge::selection::tests`. Model the scenario tables as arrays of `(participant_region: Option<&str>, conference_bridges: &[usize]) -> expected index`, iterated with `rstest`. `Bridge` snapshots become lightweight test fixtures with `stress: f64` and `region: Option<String>`. Config injection (`jicofo.local-region`) becomes a constructor argument in the port, so `withNewConfig` disappears.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::bridge::selection::tests` (already listed in the source record's `tests_to_port`). Vectors worth keeping: stress triples (0.1, 0.3, 0.8) and (0.25, 0.3, 0.8), `ConferenceBridgeProperties(1)` join order, and the unknown/null-region cases. No fixtures.

## Open questions

none
