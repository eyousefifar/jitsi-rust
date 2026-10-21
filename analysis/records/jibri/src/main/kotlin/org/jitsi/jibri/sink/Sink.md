---
id: jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sink/Sink.kt
lang: kt
loc: 32
kind: source
priority: 1
target: recorder
subsystem: sink
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTMP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---

## Purpose

Names the destination that a capturer writes to: a `path` string (jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt:27-32). The upstream TODO admits it is really an "FfmpegSink": the value is the final argument of an ffmpeg command (lines 24-26).

## In the system

Two implementations exist: `FileSink` (filesystem recording) and `StreamSink` (RTMP). `Capturer.start(sink)` takes it (jibri:.../capture/Capturer.kt:32). `FfmpegCapturer` dispatches on the concrete type to pick the streaming or recording command, appends `sink.path` as the output, and throws `UnsupportedSinkTypeException` for anything else (FfmpegCapturer.kt:85-99, 113-117; Capturer.kt:23). Services construct the sink at start: `FileRecordingJibriService` a `FileSink` (FileRecordingJibriService.kt:163-166), `StreamingJibriService` a `StreamSink` (StreamingJibriService.kt:111).

## Behavior notes

1. The interface has one property, `path`, with no format or options despite the doc comment promising them (jibri:.../sink/Sink.kt:20-32). No behavior lives here.
2. Sink type selection is structural: ffmpeg's command set depends on `is FileSink` / `is StreamSink` (FfmpegCapturer.kt:85-99). The type is the discriminator, so the port can keep exactly two variants.

## Rust design

```rust
enum Sink { File { path: PathBuf }, Stream { url: String } }
impl Sink { fn output_arg(&self) -> &str }
```
in `crates/recorder/src/sink`. The enum makes the capturer's match exhaustive and deletes `UnsupportedSinkTypeException` (Capturer.kt:23); adding a third sink becomes a compile error, which is the safety property upstream wanted. `format` and "options" from the doc comment never existed (fact 1); do not invent them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A value object built once per session; no loop, no I/O here |

## Tests and fixtures

No upstream test targets the interface; `tests_to_port` is empty for that reason. `FileSinkTest` covers the FileSink variant and `FfmpegCapturerTest` covers command selection. The Rust compiler's exhaustive match is the acceptance check for this file.

## Open questions

none
