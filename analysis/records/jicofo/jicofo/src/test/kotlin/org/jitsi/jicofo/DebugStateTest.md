---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt
lang: kt
loc: 102
kind: test
priority: 2
target: focus
subsystem: focus.util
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"

---
## Purpose

Smoke spec: every `debugState` producer emits serializable JSON.

## In the system

Touches BridgeSelector, FocusManager, ChatRoomImpl/MemberImpl, JigasiDetector, and JibriDetector debug state.

## Behavior notes

1. BridgeSelector debugState with one bridge serializes (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt:39-42).
2. FocusManager with an (empty) conference request serializes (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt:43-50).
3. ChatRoom and member debug states serialize (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt:51-63).
4. Jigasi and Jibri detector debug states serialize after processing a brewery presence carrying colibri stats (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt:64-89).

## Rust design

Port the debug-state requirement: every manager in `crates/focus` exposes a `debug_state() -> serde_json::Value`. Keep it a smoke test in Rust.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port (as smoke tests over the ported debug-state APIs). No wire fixtures needed.

## Open questions

none.
