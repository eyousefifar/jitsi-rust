---
id: jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt
lang: kt
loc: 203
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
fixtures_needed: ["ffmpeg/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---

## Purpose

Drives `FfmpegCapturer` with a mocked `JibriSubprocess` to pin the process-state-to-ComponentState mapping and the per-OS ffmpeg argv shape.

## In the system

Acceptance check of the `FfmpegCapturer` port (also named by the `Errors` record). Captures the process-state handler at launch and feeds it synthetic `ProcessState` values (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:55-74).

## Behavior notes

1. `ProcessRunning` with `frame=42` -> `ComponentState.Running`; `"Exiting with signal 2"` -> `Finished`; an error output line with exit 255 -> `Error`; exit 139 with either a normal or an unknown last line -> `Error` with `ErrorScope.SESSION` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:80-130).
2. `ProcessFailedToStart` -> `Error` with `ErrorScope.SYSTEM` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:132-146).
3. `stop()` forwards to the executor's stop (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:147-153).
4. The argv contains `x11grab` and `alsa` on Linux, `avfoundation` on mac; a session resolution replaces the `-s` value with `"2582x748"` and leaves the rest as configured; an unsupported OS throws `UnsupportedOsException` at construction (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt:154-201).

## Rust design

Port as `crates/recorder::capture::ffmpeg::capturer::tests`. The mocked subprocess becomes a trait (`Subprocess`) whose fake records the argv and emits `(state, line)` events on a channel; assert the capturer's `watch` channel ends in the expected `ComponentState`. Vectors: `"frame=42"`, `"Exiting with signal 2"`, `"rtmp://blah Input/output error"`, exit codes 255/139/2, and `Resolution(2582, 748)` -> `"2582x748"`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::capture::ffmpeg::capturer::tests`. Fixture `ffmpeg/`: the four synthetic `(ProcessState, last-line)` pairs of facts 1-2, shared with the state-machine record's sequence fixture. The argv assertions keep the OS dispatch table honest.

## Open questions

none
