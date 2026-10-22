---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt
lang: kt
loc: 114
kind: test
priority: 2
target: focus
subsystem: control.focus-manager
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
---

## Purpose

Tests conference bridge-version pinning: `pinConference`, `unpinConference`, `getPinnedConferences`, `getBridgeVersionForConference`, driven by a `FakeClock`. Note: despite the `bridge` package, the pinned state lives in `FocusManager` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:73,328-375), not `BridgeConfig`.

## In the system

Acceptance check for the FocusManager pin map. It is the only test of pin expiry semantics.

## Behavior notes

1. Three pins (10/12/14 minutes) all report their versions through `getBridgeVersionForConference` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt:45-53).
2. Pins expire lazily on the clock: after 11 minutes the 10-minute pin is gone, the others remain (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt:56-61).
3. `unpinConference` removes only the named conference (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt:84-90).
4. Re-pinning an existing conference replaces the version and restarts its expiry window: after elapse(4m) a new 10-minute pin on conf1 outlives conf2's original 12-minute pin (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt:92-104).
5. All operations go through one `FocusManager` per context; `mockk()` services and a `FakeClock` are the only collaborators (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt:42-43,77-78).

## Rust design

Port as `crates/focus::focus_manager::pin_tests` behind the same module as the `FocusManager` port. Replace `FakeClock` with an injected `dyn Clock` or `tokio::time::pause()` + `advance`; expiry must stay lazy (checked on read) to match fact 2. Store pins as `HashMap<Jid, PinnedConference { jvb_version, expires_at }>`. When the FocusManager.kt source record is written, add this test to its `tests_to_port`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::focus_manager::pin_tests`. Vectors worth keeping: durations 10/12/14 min, versions "1.1.1"/"2.2.2"/"3.3.3", and the elapse sequence 11 -> +2 -> +2. No fixtures.

## Open questions

none
