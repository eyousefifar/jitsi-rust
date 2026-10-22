---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt
lang: kt
loc: 103
kind: test
priority: 2
target: recorder
subsystem: recorder.selenium.checks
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
---

## Purpose

Kotest spec for `TileSizeStatusCheck`. It pins when a tile-size mismatch is reported (a metrics counter callback), and that the check never ends a session.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]. The spec builds the check with `requested = Resolution(1280, 720)`, threshold `2`, and a counting closure (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt:36-37).

## Behavior notes

1. Fewer tiles than requested (`TileLayout(1, 1298x730)` for a 2-tile request) is not a mismatch, because one tile fills the canvas (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt:40-47).
2. More tiles (`TileLayout(3, 851x479)`) and an exact match (`TileLayout(2, 1280x720)`) are not mismatches either; only an exact tile count with a different size (`TileLayout(2, 1276x718)`) fires, exactly once over repeated runs (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt:55-83).
3. A match or an unreadable layout (`null`) stops the checking: the page is read exactly once (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt:63-75, 84-93).
4. Every case returns `null`: a recording of the wrong size beats no recording (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheckTest.kt:94-101).

## Rust design

Port into `crates/recorder::selenium::status_checks` tests. Port the closure as a `FnMut() -> ()` / channel counter; keep the vectors `TileLayout(1, 1298x730)`, `(2, 1276x718)`, `(3, 851x479)`, `(2, 1280x720)` and the read-once stop condition (assert via a read counter, not MockK).

## Performance opportunities

None applies. One layout probe per poll round, then the check retires itself.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::selenium::status_checks` test module. No fixtures; the layouts above are the vectors.

## Open questions

none.
