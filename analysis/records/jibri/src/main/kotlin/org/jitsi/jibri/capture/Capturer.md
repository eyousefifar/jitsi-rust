---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt
lang: kt
loc: 38
kind: source
priority: 1
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
---

## Purpose

`Capturer` is the one-method-pair abstraction for "a process which will capture media": `start(sink)` and `stop` (jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt:25-38). It also defines the two capture errors: `UnsupportedOsException` and `UnsupportedSinkTypeException` (jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt:22-23).

## In the system

`FfmpegCapturer` is the only implementation (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:47-56). `FileRecordingJibriService` and `StreamingJibriService` construct it, call `start(sink)` after the browser joins the call, and `stop()` in teardown (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:121, 211, 221; jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt:99, 143, 153).

## Behavior notes

1. The interface carries no state and no status; implementations are `StatusPublisher`s in their own right (jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt:28-38; jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:56).
2. `UnsupportedOsException` defaults its message to "Jibri does not support this OS"; `UnsupportedSinkTypeException` names the sink class (jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt:22-23).
3. `stop` has no return value; failure reporting happens through the implementation's status channel, not the call (jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt:34-37; jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:158-166).

## Rust design

`trait Capturer` with `async fn start(&mut self, sink: &Sink) -> Result<(), CaptureError>` and `async fn stop(&mut self)`, where `CaptureError::{UnsupportedOs, UnsupportedSink}` replaces the exceptions. With exactly one implementation, keep the trait: it marks the seam where a future capturer (e.g. a native screen reader instead of x11grab) would plug in, and tests can fake it. The services hold `Box<dyn Capturer>` or a generic parameter; either is safe because the service is the only accessor, so no locking is added.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Two async calls per session; no per-packet or per-message dimension (docs/10#5 items 1-6) |

## Tests and fixtures

No dedicated upstream test. `FfmpegCapturerTest` covers the implementation; the trait needs no test of its own, so `decision: port` carries this written reason in place of `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

none.
