---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt
lang: kt
loc: 75
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium.checks
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
---

## Purpose

One-shot verification that the client gave the recorded tiles the resolution the request asked for. It fires a callback on mismatch and increments a metric there. It never returns a `SeleniumEvent`: a recording of the wrong size is still better than no recording, so a mismatch must not stop the session (jibri:.../selenium/status_checks/TileSizeStatusCheck.kt:24-37).

## In the system

It implements `CallStatusCheck` (jibri:.../status_checks/CallStatusCheck.kt:10-17). `RecordingProfiles.createTileSizeCheck` builds it, and only when the profile has both a tile resolution and a tile count (jibri:.../service/RecordingParams.kt:72-76). Both `FileRecordingJibriService` and `StreamingJibriService` pass it as an extra check whose `onMismatch` increments the tile-size-mismatch metric (jibri:.../service/impl/FileRecordingJibriService.kt:125-127; StreamingJibriService.kt:103-105). `JibriSelenium` appends extra checks after the fixed list (jibri:.../selenium/JibriSelenium.kt:241).

## Behavior notes

1. The `done` flag makes the comparison happen at most once per session (TileSizeStatusCheck.kt:48, 51-53).
2. An unreadable tile layout marks the check done and skips it (lines 55-60).
3. A layout with a different tile count returns null and waits: a tile size only says something about the canvas when the client shows exactly the requested count (lines 61-64).
4. At the requested count it compares once: equal sizes log info; a mismatch logs an error and calls `onMismatch` (lines 66-72).
5. `run` always returns null (line 73). The alarm path is the metric, not a state transition.

## Rust design

A one-shot struct in `crates/recorder/src/selenium/checks.rs`: `tile_resolution: Resolution`, `tile_count: u32`, `done: bool`, and `on_mismatch: impl FnMut()`. The port keeps the once-per-session semantics, including the skip on unreadable layout. `getTileLayout` goes through the `CallPage` trait, so a fake drives the tests.

## Performance opportunities

None applies. It runs one JavaScript evaluation per session at most (fact 1), and stops evaluating after the first comparable layout. Checklist items 1-5 (docs/10#5) have no measurable cost here.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt`. It covers the wait-for-count behavior, the single comparison, and the mismatch callback. No fixtures needed.

## Open questions

none.
