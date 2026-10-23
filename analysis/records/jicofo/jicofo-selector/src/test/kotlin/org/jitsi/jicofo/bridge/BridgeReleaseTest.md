---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt
lang: kt
loc: 218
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"

---
## Purpose

End-to-end scenario spec: rolling upgrade of the bridge fleet while conferences pin to versions.

## In the system

Simulates adding new-release bridges in drain, then switching. Drives `BridgeSelector.selectBridge` with explicit `version` pins and `ConferenceBridgeProperties` maps.

## Behavior notes

1. Selection prefers existing conference bridges and the least loaded; a non-matching or inconsistent version pin returns null (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt:62-77).
2. max-participants-per-bridge is honored: a full bridge is skipped, all-full falls back to least loaded (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt:78-99).
3. A drained new bridge with stress 0 is not selected for unpinned conferences, but is selected when the version pins to it (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt:101-105).
4. Conferences already on old bridges stay there even after old bridges are drained (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt:191-195).

## Rust design

Port as an ordered scenario test in `crates/focus` over the selector: version pinning + drain + capacity. The `FakeClock` becomes injected time (`tokio::time::pause`).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the three-bridge old/new scenario setup (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt:56-58, 102-110) and the drain flip at 183-184.

## Open questions

none.
