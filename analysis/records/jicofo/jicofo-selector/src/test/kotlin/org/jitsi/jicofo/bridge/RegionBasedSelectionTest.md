---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt
lang: kt
loc: 216
kind: test
priority: 2
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"

---
## Purpose

Spec for region-aware bridge selection: local region first, then region groups, then global least stress.

## In the system

Exercises `RegionBasedBridgeSelectionStrategy` with a 5-region x 3-stress bridge matrix, with and without `jicofo.bridge.region-groups`.

## Behavior notes

1. Within one region: prefer existing conference bridges, skip full (max-participants) bridges, then lowest stress (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:50-78).
2. Across regions with no groups: local region first, then least stress anywhere (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:79-112).
3. With region groups: a region with no bridges prefers group siblings over other regions (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:116-135); initial selection lands in the local group even outside the exact region (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:155-157).
4. The config at jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:166-174 sets `jicofo.local-region`, the strategy, and groups.

## Rust design

Port as the `region_based` strategy in `crates/focus`: tiered ordering (in-conference, in-region, in-group, global) with capacity checks. Region groups come from the expanded config map.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the 5x3 bridge matrix (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:185-190) and stress tiers Low/Medium/High = 0.0/0.3/0.9 (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/RegionBasedSelectionTest.kt:212-216).

## Open questions

none.
