---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt
lang: kt
loc: 289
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"

---
## Purpose

Main spec for `BridgeSelector`: operational status, stress ordering, version mixing, split/visitor strategies, lost-bridge metric.

## In the system

Drives [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]] with a FakeClock across all selection strategies.

## Behavior notes

1. Selecting a bridge increments its corrected stress via `endpointAdded()` (recent-use accounting) (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:42-50).
2. Non-operational bridges are excluded; failure state is sticky until `failureResetThreshold` elapses (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:52-74).
3. Least-stress wins; recent additions keep weight until `participantRampupInterval` passes (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:75-114).
4. Version pinning: explicit version selects only matching bridges; conference bridges pin their version implicitly (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:115-137).
5. Removing a bridge from the selector falls back to the best remaining, per region (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:139-163).
6. Split strategy avoids bridges the conference already uses when others exist (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:164-203).
7. Visitor strategy splits visitors and participants onto different bridges (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:204-223).
8. Removing a bridge increments the `lostBridges` metric unless it was in graceful shutdown (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:224-242).
9. A disabled perf context benchmarks 500 bridges x 1000 selections in the worst-case region branch (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:243-271).

## Rust design

Port all strategy behaviors into `crates/focus::bridge` with the sticky-failure and ramp-up windows driven by an injected clock. Keep the `lostBridges` counter (metrics) and graceful-shutdown exception.

## Performance opportunities

Selection runs per participant join. At 500 bridges the upstream perf context exists because config caching dominated; in Rust keep `select` allocation-light (no per-call map clones). Gain: sub-microsecond selection at 500 bridges. Risk: low.

## Tests and fixtures

decision: port. decision: port. Vectors: stress sets 0.1/0.23/0.0 and sticky-failure clock elapse (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt:75-114); strategy configs at 275-289.

## Open questions

none.
