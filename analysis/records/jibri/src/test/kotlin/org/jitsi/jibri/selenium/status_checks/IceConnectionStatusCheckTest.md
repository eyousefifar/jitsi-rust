---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt
lang: kt
loc: 65
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
---

## Purpose

Drives `IceConnectionStatusCheck` with a `FakeClock` to pin when `IceFailedEvent` fires: only after a non-empty call stays ICE-disconnected beyond the timeout; recovery resets the window.

## In the system

Acceptance check of the `IceConnectionStatusCheck` port. Uses a fake clock, a `CallPage` mock with switchable `isIceConnected`, and a non-empty call throughout (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt:15-22).

## Behavior notes

1. While ICE is connected, ten 1-second-apart runs never fire (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt:24-31).
2. While disconnected, ten runs over ~10 s stay `null`, and after a further 20 s of elapsed time the check fires `IceFailedEvent` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt:33-44).
3. A disconnect followed by a reconnect never fires: ten 1-second runs during the outage stay `null`, then ten 10-second runs after recovery stay `null` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt:46-63).

## Rust design

Port as `crates/recorder::selenium::status_checks::ice_connection::tests` with the injected clock from the source record and a fake `CallPage` with switchable `is_ice_connected` / `is_call_empty` returns. Fact 2's boundary is the important one: the 10 s of null runs plus the 20 s jump pin both the refresh-on-success rule and the strictly-greater timeout comparison.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::selenium::status_checks::ice_connection::tests`. Vectors: the run/elapsed sequences (10x1 s, +20 s, 10x10 s) and the event name `IceFailedEvent`. No fixtures.

## Open questions

none
