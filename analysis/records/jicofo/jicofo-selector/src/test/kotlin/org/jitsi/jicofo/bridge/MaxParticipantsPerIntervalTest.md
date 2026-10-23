---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt
lang: kt
loc: 148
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

Spec for the per-conference `max-bridge-participants-per-interval` rate limit in bridge selection.

## In the system

Exercises `RegionBasedBridgeSelectionStrategy` and `IntraRegionBridgeSelectionStrategy` with `ConferenceBridgeProperties.recentlyAddedParticipants`. The limit protects a bridge from one conference ramping too fast.

## Behavior notes

1. Default config disables the limit (-1); selection ignores recently-added counts (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt:46-54).
2. With the limit set, selection stays below it, switches bridges at the limit, prefers a bridge the conference already uses, and falls through to least-loaded when all are over (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt:55-91).
3. Initial selection with no conference bridges ignores the limit (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt:88-90).
4. The last-resort tier intentionally ignores the limit so allocation never fails (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt:102-121).
5. The limit is per-conference: it does not change `Bridge.isOverloaded` or other conferences' selections (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/MaxParticipantsPerIntervalTest.kt:123-139).

## Rust design

Port the per-conference rate limit as a field on the ported `ConferenceBridgeProperties` compared inside `select()` in `crates/focus`; the fallback tier bypasses it by design.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
