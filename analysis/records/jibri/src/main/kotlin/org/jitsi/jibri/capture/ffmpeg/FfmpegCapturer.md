---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt
lang: kt
loc: 167
kind: source
priority: 1
target: recorder
subsystem: recorder.capture
status: done
decision: port
risk: high
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt"]
fixtures_needed: ["ffmpeg/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/OsDetector.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Resolution.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
---
## Purpose

`FfmpegCapturer` launches ffmpeg to capture the configured audio and video devices and write to a `Sink` (a file path or an RTMP URL) (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:43-56). It translates ffmpeg's output lines and process state into `ComponentState` updates for the service above it.

## In the system

`FileRecordingJibriService` and `StreamingJibriService` construct it with the per-session capture resolution, register it as a sub-component, call `start(sink)` once the browser has joined, and `stop()` on teardown (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:121, 169, 211, 221; jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt:99, 114, 143, 153). It wraps a `JibriSubprocess` and is a `StatusPublisher<ComponentState>` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:56-60).

## Behavior notes

1. The ffmpeg command line comes from config, selected by OS (Linux/macOS) and sink kind (recording/streaming), with the sink path appended (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:83-104, 69-80). Unsupported OS or sink throws at construction or start (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:91, 99, 103).
2. `start(sink)` replaces the value after the size argument (`-s` on Linux, `-video_size` on macOS) with the per-session resolution; without a resolution the configured command runs unchanged. A missing size argument logs an error and keeps the configured size (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:62-66, 110-133).
3. Every process state update parses `mostRecentOutput` with `OutputParser.parse`, converts to an `FfmpegEvent` using whether the process is still running, and feeds the `FfmpegStatusStateMachine` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:139-156).
4. `ProcessFailedToStart` bypasses output parsing and transitions with `FfmpegFailedToStart` (SYSTEM scope) (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:140-147).
5. A process exit converts even a "normal"-looking last line into `FfmpegExited` with `QuitUnexpectedly`, because ffmpeg exiting at all is a failure unless the FINISHED line arrived first (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt:38-59; jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:148-155).
6. State machine transitions publish `ComponentState` (`StartingUp` -> `Running` on the encoding line; errors carry the ffmpeg error) (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:158-161; jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt:71-80).
7. `stop()` delegates to `JibriSubprocess.stop`: graceful stop with a 10 s wait, then destroy-forcibly with a 10 s wait, then wait for the output-logger task (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:163-166; jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:90-109).
8. ffmpeg's stdout/stderr goes line by line to a dedicated `ffmpeg` logger with a rotating file handler; the same lines drive state (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:67; jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:55-67).
9. `COMPONENT_ID = "Ffmpeg Capturer"` keys the health registry entry in the services (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:63).

## Rust design

`FfmpegCapturer` owns a `tokio::process::Child` plus one reader task per output stream. `start(sink)` builds the argv from the same four config lists (facts 1-2), spawns, and spawns readers that push `(line, running)` into the state machine task. The state machine is the faithful port of `FfmpegStatusStateMachine` (its own record); this file keeps only the wiring of facts 3-6 and publishes `ComponentState` on a `watch` channel the service subscribes to. `stop` implements fact 7: `Child::kill` after a `tokio::time::timeout` window mirrors TERM-then-KILL; the child pid group matters (ffmpeg spawns no children, so a plain kill suffices — upstream's `ProcessWrapper` destroy path remains the fallback shape, jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt).

Map to tokio process supervision per the batch brief: the capturer task is supervised by its service task; an unexpected child exit is an event, not a panic. Log forwarding uses `tracing` with a per-session ffmpeg span instead of upstream's dedicated logger+handler (fact 8) — same output, no extra thread.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Line reading with a reusable `String` buffer (`read_line` into a reused buffer) | Zero steady-state allocation per ffmpeg output line | low | Checklist item 1: ffmpeg logs several lines per second during a recording; heap churn per line is waste (docs/10#2 S1) |
| Rate-limit duplicate state-machine inputs (repeated encoding lines) | Skips redundant transitions/wakeups | low | Checklist item 3: each line currently wakes the state chain; ffmpeg repeats status lines every ~1 s |

Checklist (docs/10#5): 1. per-line allocation, reducible to zero. 2. one copy per line (kernel -> buffer), unavoidable. 3. one channel send per line; fine. 4. syscalls: the child owns the device capture; we only read two pipes. 5. at 10x: more concurrent sessions, each one child + two readers; memory is flat. 6. technique: async task + bounded channel. Media bytes never pass through this process boundary — ffmpeg writes the sink itself, so no per-frame cost exists here.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt` (jibri:src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.kt covers command building for OS/sink combos and the resolution substitution; it uses a fake subprocess). Fixture `ffmpeg/`: the output-line set listed in the Errors record, plus a recorded short ffmpeg run for the integration check. Risk:high gate = the command-building fixtures plus the state-transition test.

## Open questions

1. Upstream launches the X11/x grab through the configured command only; confirm no other in-process capture dependency exists when porting deployment (the config lists are the single source, jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:69-80). Resolve by diffing the default config in docker-jitsi-meet. blocked: diffing the default config in docker-jitsi-meet — not answerable statically in this pass
2. `ProcessWrapper` stop semantics (signal choice TERM vs KILL order) are cited but owned by its own record; confirm there before finalizing the stop timeout constants. blocked: not answerable from the corpus; needs port-time verification

## 