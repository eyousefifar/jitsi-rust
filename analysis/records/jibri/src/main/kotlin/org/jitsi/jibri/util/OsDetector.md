---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/OsDetector.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/OsDetector.kt
lang: kt
loc: 31
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---

## Purpose

Maps the JVM `os.name` property to one of three values: `MAC`, `LINUX`, or `UNSUPPORTED`. It is the switch that picks the per-OS ffmpeg command.

## In the system

Only `FfmpegCapturer` uses it. The capturer takes an `OsDetector` (default-constructed) and calls `getOsType()` once in its init block to choose the ffmpeg command table (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:49, 84-104). Tests inject a mock (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:53, 78, 155, 168, 185, 197).

## Behavior notes

1. `OsType` has exactly three values: `MAC`, `LINUX`, `UNSUPPORTED` (jibri:src/main/kotlin/org/jitsi/jibri/util/OsDetector.kt:19-23).
2. The mapping is exact-string: `"Mac OS X"` to MAC, `"Linux"` to LINUX, everything else to UNSUPPORTED (OsDetector.kt:26-30).
3. `UNSUPPORTED` makes the capturer throw `UnsupportedOsException` at construction (FfmpegCapturer.kt:103).
4. The choice is read once, at capturer construction, never re-checked (FfmpegCapturer.kt:84).

## Rust design

Drop reason: the runtime indirection exists for JVM testability (mock injection). In Rust the OS is a compile-time fact: `cfg!(target_os = "macos")` / `cfg!(target_os = "linux")` select the ffmpeg command table inside the [jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt] port. The observable behavior — per-OS command selection and refusal to run on other OSes — stays in the capturer record, which is where the port lives. This file itself contributes no portable logic.

## Performance opportunities

None applies. One string comparison at startup.

## Tests and fixtures

No direct test exists. `FfmpegCapturerTest.kt` covers the three branches through the capturer and is listed in that record. Nothing to port here.

## Open questions

none.
