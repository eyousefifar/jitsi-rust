---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt
lang: kt
loc: 93
kind: test
priority: 2
target: recorder
subsystem: recorder.service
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Xrandr.kt]]"
---

## Purpose

Pins `Screen.prepare`/`Screen.restore`: which xrandr resolution is set and returned for a session, how failures propagate, and what the disabled-xrandr path does.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/Screen.kt]]. The spec mocks `Xrandr` and uses `defaultResolution = 1920x1080`, `canvas = 2582x748` (jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt:34-40).

## Behavior notes

1. xrandr enabled, no canvas: `prepare(null)` sets the default resolution and returns it, because an earlier session may have left another mode (jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt:42-51).
2. xrandr enabled, canvas given: `prepare(canvas)` sets and returns the canvas (jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt:52-61).
3. An `XrandrException` from `setResolution` fails `prepare`, but `restore()` never throws (jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt:62-71).
4. xrandr disabled: `prepare(null)` returns `null`, no xrandr call is made, `restore` is a no-op, and `prepare(canvas)` panics (`IllegalStateException`) because validation must have refused the canvas (jibri:src/test/kotlin/org/jitsi/jibri/service/ScreenTest.kt:81-92).

## Rust design

Port into `crates/recorder::service::screen` tests. Put `Xrandr` behind a trait so the test injects a fake that records `set_resolution` calls and can be told to fail. Fact 3 becomes: `prepare` returns the error, `restore` swallows it. Fact 4's panic becomes a `debug_assert!`/`expect` on an invalid state.

## Performance opportunities

None applies. Two xrandr subprocess calls per session at most.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service::screen` test module beside [[jibri:src/test/kotlin/org/jitsi/jibri/util/XrandrTest.kt]]'s port. No fixtures.

## Open questions

none.
