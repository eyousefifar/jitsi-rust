---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorSelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorSelectionStrategy.kt
lang: kt
loc: 54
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
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/RegionBasedBridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt]]"
---
## Purpose

Bridge selection wrapper for visitors mode (large meetings, docs/03-control-plane.md#2.1 "Visitors" row). It keeps visitors and non-visitor participants on separate bridge sets when possible, delegating each category to its own configured sub-strategy (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorSelectionStrategy.kt:19-22).

## In the system

Configured as `jicofo.bridge.selection-strategy = VisitorSelectionStrategy` together with `participant-selection-strategy` and `visitor-selection-strategy` (reference.conf:48-55; BridgeConfig.kt:78-93). Construction reads both sub-strategies eagerly and fails fast if either is unset (VisitorSelectionStrategy.kt:24-30). `BridgeSelector.select` invokes it like any strategy (BridgeSelector.kt:216-220); the resulting bridge becomes a `Colibri2Session` whose `visitor` flag matches the participant category ([jicofo:.../colibri/ColibriV2SessionManager.kt]; Colibri2Session.kt:67-68). The manager warns when scarcity forces a mismatched session (ColibriV2SessionManager.kt:637-641). Pairs with [jicofo:.../VisitorTopologyStrategy.kt] for the cascade shape.

## Behavior notes

1. Eligible bridges for a participant are: bridges not in the conference, plus bridges already used for the same category (`conferenceBridge.visitor == participantProperties.visitor`) (VisitorSelectionStrategy.kt:37-41).
2. The conference-bridge map is filtered to the same category before delegation (VisitorSelectionStrategy.kt:42).
3. The sub-strategy is chosen by the participant's visitor flag (VisitorSelectionStrategy.kt:44-48).
4. If typed selection returns null, it retries once with the unfiltered bridge set and full conference map, deliberately allowing mixing (comment: "If there are no available bridges filtered by participant type, allow mixing") (VisitorSelectionStrategy.kt:50-52).
5. The sub-strategy's own `doSelect` is called directly, not its `select` override — so sub-strategy warnings (for example RegionBased's Octo warning) do not fire here, and the base-class initial-bridge logging in `select` is skipped (VisitorSelectionStrategy.kt:50-52; contrast BridgeSelectionStrategy.kt:39-76).

## Rust design

A `VisitorStrategy` struct holding two boxed `dyn BridgeSelectionStrategy` handles (`participant`, `visitor`). Construction at config-load time returns an error when either sub-strategy name is missing (fact from VisitorSelectionStrategy.kt:24-30). `do_select` reproduces facts 1-4: partition candidates and conference view by category, delegate, then fall back to the unfiltered call. Note fact 5 in the design: delegation calls the trait's `do_select` method, not the outer `select` wrapper, so the wrapper stays composable without double warnings. No state, no async; `tracing` unused here but retained for parity of the crate's logger setup.

## Performance opportunities

None applies. Two extra filter passes over n bridges per join (checklist item 5: negligible at 10x scale; join-rate cost is dominated by the Colibri2 IQ round-trip).

## Tests and fixtures

Port the visitor-bridge-selection cases of `BridgeSelectorTest.kt` (the only test file referencing this strategy). Cover: category separation, the mixing fallback when the typed set is exhausted, and the missing-config error.

## Open questions

1. Whether the mixing fallback (fact 4) should also flip the session's visitor flag downstream; upstream logs a mismatch warning at ColibriV2SessionManager.kt:637-641 and proceeds. Resolve when porting allocation; keep the warning. resolved: keep the warning + proceed: ColibriV2SessionManager.kt:637-641 logs the mismatch and continues — parity preserves exactly that
