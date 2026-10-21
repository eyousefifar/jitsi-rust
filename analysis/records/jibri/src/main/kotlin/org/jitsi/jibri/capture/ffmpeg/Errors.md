---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt
lang: kt
loc: 29
kind: source
priority: 1
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt"]
fixtures_needed: ["ffmpeg/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
---

## Purpose

The ffmpeg error taxonomy. Each type pairs an `ErrorScope` (SESSION vs SYSTEM) with the offending output line, and one type overrides retry behavior (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:22-29).

## In the system

`OutputParser` produces these values from ffmpeg output lines, `FfmpegStatusStateMachine` moves to `ComponentState.Error` with them, and `JibriManager` checks `ErrorScope.SYSTEM` to decide health impact and `shouldRetry()` to fill XMPP responses (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:139-156; jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt:266-274).

## Behavior notes

1. `FfmpegFailedToStart` is the only SYSTEM-scoped value: a dead ffmpeg binary poisons the instance (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:23). Everything else is SESSION-scoped (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:24-29).
2. `FfmpegError` extends `JibriError`; the default `shouldRetry` is true (jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:25).
3. `BadRtmpUrl` is the only no-retry error: retrying a bad stream URL can never succeed (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:25-27).
4. `FfmpegUnexpectedSignal`, `BrokenPipe`, and `QuitUnexpectedly` carry the triggering output line as their detail and keep retry=true (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:24, 28-29).
5. `FfmpegFailedToStart` is an object (no detail); the other four carry `outputLine` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt:23-29).

## Rust design

`enum FfmpegError { FailedToStart, UnexpectedSignal(String), BadRtmpUrl(String), BrokenPipe(String), QuitUnexpectedly(String) }` with `fn scope(&self) -> ErrorScope` and `fn should_retry(&self) -> bool` implementing facts 1-4. It converts into the shared `JibriError` shape the manager and XMPP API consume. Pure data; direct port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Values constructed at most once per ffmpeg state change; no hot path (docs/10#5 items 1-6) |

## Tests and fixtures

`FfmpegCapturerTest` drives these through parsed output lines (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt). Fixture `ffmpeg/`: sample ffmpeg output lines for each classification (encoding, finished, bad RTMP URL, signal, broken pipe), shared with the OutputParser record.

## Open questions

none.
