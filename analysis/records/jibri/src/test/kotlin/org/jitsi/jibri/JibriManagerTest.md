---
id: jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt
lang: kt
loc: 140
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
---

## Purpose

Drives a real `JibriManager` with a mocked `Xrandr` to pin the start-failure contract: validation errors never make the instance busy, and screen-preparation failures publish UNHEALTHY.

## In the system

Acceptance check of the `JibriManager` port. Constructs `JibriManager()` and `JibriManager(Screen(...))` directly; statuses are collected through `addStatusHandler` (jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt:42-79).

## Behavior notes

1. An invalid RTMP URL (`rtmp://a.rtmp.youtube.com/live2/oooo`) throws `BadRequestException` and the instance stays idle with zero published statuses — publishing BUSY would drop it from the brewery (jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt:57-68).
2. With xrandr enabled, a start sets the resolution before any service is created; an `XrandrException` from prepare publishes exactly `ComponentHealthStatus.UNHEALTHY` and the manager stays idle (jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt:70-94).
3. Recording params `"1280x720"` with tile layout `"2"` map to `Resolution(2582, 748)`; without params the default `Resolution(1920, 1080)` is set (jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt:95-115).
4. With xrandr disabled, a tile-layout start is refused with `BadRequestException` and xrandr is never touched (jibri:src/test/kotlin/org/jitsi/jibri/JibriManagerTest.kt:118-139).

## Rust design

Port as `crates/recorder::manager::tests`. Inject a `ScreenPrep` trait whose mock fails with a typed error, and collect statuses from the manager's `watch` channel instead of `addStatusHandler`. Assert facts 1-4; the busy-never-set and statuses-empty assertions are the regression guards for the single-use mode. Use `tokio::time::pause()` for the usage timeout.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::manager::tests`. Vectors: `"1280x720"` + `"2"` -> `2582x748`, the YouTube RTMP prefix, and the UNHEALTHY-on-prep-failure sequence. No fixtures; the `Xrandr` mock is the seam.

## Open questions

none
