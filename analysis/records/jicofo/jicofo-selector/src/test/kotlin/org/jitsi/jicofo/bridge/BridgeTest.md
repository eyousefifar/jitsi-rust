---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt
lang: kt
loc: 147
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"

---
## Purpose

Spec for `Bridge` state: comparison order, sticky non-operational state, and independent stats updates.

## In the system

Tests [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]] directly with a FakeClock and colibri2 stats extensions.

## Behavior notes

1. `Bridge.compare`: operational before non-operational, non-graceful-shutdown before shutdown, then lower corrected stress (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt:29-74).
2. `isOperational=false` is sticky: elapsing 100x the threshold while false keeps it false; setting true then false again recovers only after a full threshold (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt:75-101).
3. `setStats` updates stress, region, relayId, version, shutdown and drain flags independently (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt:102-122, helper 125-147).

## Rust design

Port as `crates/focus` `Bridge` struct: an `OperationalState` with sticky-failure timing via injected clock, and a `partial_cmp` implementing the three-tier order. Stats parsing input is a colibri2 stats map from `crates/protocol`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
