---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt
lang: kt
loc: 65
kind: source
priority: 1
target: recorder
subsystem: recorder.subprocess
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
---

## Purpose

The value type that describes one child-process observation: an alive/exited/failed state plus the process's most recent output line. It is the message carried from the publisher to every consumer.

## In the system

Produced by `ProcessStatePublisher` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:71, 87) and by `JibriSubprocess` on launch failure (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:74). `JibriSubprocess` republishes every update to its own subscribers (JibriSubprocess.kt:54). Consumers: `FfmpegCapturer.onFfmpegProcessUpdate` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:139-153) and `PjsuaClient` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:75).

## Behavior notes

1. `ProcessState` is a data pair: `runningState: AliveState` and `mostRecentOutput: String` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt:24-27).
2. `AliveState` is sealed with exactly three cases: `ProcessRunning`, `ProcessExited(exitCode: Int)`, `ProcessFailedToStart` (ProcessState.kt:32-47).
3. The `RUNNING` status is documented to mean only "alive now"; the component's logical state may already be `Status.FINISHED` and awaiting clean shutdown (ProcessState.kt:50-55). This split between liveness and logical state is what lets the ffmpeg stop flow work.
4. `ProcessExited.toString` appends `" exit code: <n>"` (ProcessState.kt:41-45); these strings land in logs such as the capturer's abrupt-quit line (FfmpegCapturer.kt:150). Log text, not wire format.
5. Consumers pattern-match on the case: the capturer treats `ProcessFailedToStart` separately because there is no output yet, and reads `mostRecentOutput` for parsing otherwise (FfmpegCapturer.kt:141-153); the pjsua client checks `ProcessExited` (PjsuaClient.kt:75).

## Rust design

One enum plus one struct, no traits:

- `enum AliveState { Running, Exited { exit_code: i32 }, FailedToStart }` — replaces the three Kotlin classes; `Exited` carries the code.
- `struct ProcessState { running_state: AliveState, most_recent_output: String }`.

Plain value type, `Clone`, no locks, no async. Ownership: each publisher task constructs it and hands it to subscribers by value through the channel chosen in the publisher record. The `toString` formats need no port: Rust logging uses `tracing` fields, and the exact log text is not behavior.

## Performance opportunities

None applies. One small allocation per process-state update (one per ffmpeg stdout line plus one per 2 s tick); the string is the payload, so it is irreducible.

## Tests and fixtures

No direct upstream test exists; the type is exercised through `JibriSubprocessTest.kt` and `ProcessWrapperTest.kt`, listed in their own records. Reason `tests_to_port` is empty: the port is covered by those ports' tests, which assert on `AliveState` values.

## Open questions

none.
