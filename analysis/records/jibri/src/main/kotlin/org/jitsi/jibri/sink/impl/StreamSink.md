---
id: jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt
lang: kt
loc: 27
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---

## Purpose

Wraps a network stream destination, currently an RTMP URL, as a `Sink` (jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt:22-27). `path` is the URL; the class is a named string.

## In the system

`StreamingJibriService` builds it from `streamingParams.rtmpUrl` and passes it to `capturer.start(sink)` (jibri:.../service/impl/StreamingJibriService.kt:111, 143). `FfmpegCapturer` selects the streaming command variant and appends the URL as ffmpeg's output (FfmpegCapturer.kt:87-99, 113-117). The URL is validated upstream by `RtmpUrlValidator` before the service exists.

## Behavior notes

1. `url` and `path` are the same string; the type carries no scheme check, port, or credentials handling (jibri:.../StreamSink.kt:25-27).
2. The concrete type is the discriminator ffmpeg uses to pick the streaming command (FfmpegCapturer.kt:87-94). Behavior beyond that lives in the ffmpeg command definitions.

## Rust design

`Sink::Stream { url: String }`, the enum variant from the `Sink` record. The RTMP connection itself is ffmpeg's job; the Rust port supervises ffmpeg with `tokio::process` and never parses RTMP, so this type stays a value object. Validation belongs to `RtmpUrlValidator` at request time, not here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One value per session; no data flows through this type |

## Tests and fixtures

No upstream test targets this class; `tests_to_port` is empty for that reason. Command selection is covered by `FfmpegCapturerTest`. The Rust acceptance check is the exhaustive `Sink` match in the capturer.

## Open questions

none
