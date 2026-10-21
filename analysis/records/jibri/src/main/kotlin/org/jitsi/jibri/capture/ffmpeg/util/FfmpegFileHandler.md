---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt
lang: kt
loc: 26
kind: source
priority: 1
target: recorder
subsystem: recorder.capture.ffmpeg
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing-appender]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/PjsuaFileHandler.kt]]"
---

## Purpose

An empty subclass of `java.util.logging.FileHandler`. It exists only so the JUL logging config can route the `ffmpeg` logger's output to its own file, separate from jibri's log (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt:22-26).

## In the system

`FfmpegCapturer` builds the one `ffmpeg` logger with this handler: `getLoggerWithHandler("ffmpeg", FfmpegFileHandler())` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:67). `getLoggerWithHandler` disables parent handlers, so ffmpeg lines go only to this file (jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt:69-72). `JibriSubprocess` writes every child stdout line to that logger (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:55-64).

## Behavior notes

1. The class adds no members; all behavior is inherited `FileHandler` configuration from the logging config file (FfmpegFileHandler.kt:26).
2. Observable behavior: every ffmpeg stdout line is logged under logger name `ffmpeg` to a dedicated file, and not to jibri's normal log (FfmpegCapturer.kt:67; LoggingUtils.kt:70).
3. Log lines are raw child output, one per line, written by a task on the io pool (JibriSubprocess.kt:56-63).

## Rust design

Do not port the class. `tracing` needs no subclass trick. Port the behavior: a dedicated non-blocking file appender (`tracing-appender`) whose layer only accepts events from the ffmpeg child-output target, and a reader task that forwards child stdout lines to it. Keep the separate-file property; operators grep this file for recording failures.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One log write per ffmpeg status line (a few per second). Use the non-blocking appender so a slow disk never blocks the supervision loop; that is a design default, not an accepted optimization.

## Tests and fixtures

None upstream; none needed. Acceptance check: ffmpeg lines appear in the dedicated file and not in the main log.

## Open questions

none
