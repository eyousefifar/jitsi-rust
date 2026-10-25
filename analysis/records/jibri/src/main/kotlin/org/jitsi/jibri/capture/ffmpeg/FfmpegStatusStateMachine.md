---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt
lang: kt
loc: 138
kind: source
priority: 1
target: recorder
subsystem: recorder.capture.ffmpeg
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---
## Purpose

Turns ffmpeg output lines and process aliveness into `ComponentState` transitions. It is jibri's failure detector for the ffmpeg child process. It classifies an event, picks the next state, and notifies listeners only on real state changes (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt:71-138).

## In the system

`FfmpegCapturer` owns the only instance (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:60). The capturer registers two hooks: process updates feed `transition` (FfmpegCapturer.kt:106, 139-156), and state transitions feed `publishStatus` (FfmpegCapturer.kt:107, 158-161). The notification plumbing is the `NotifyingStateMachine` base class, which keeps a handler list (jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt:20-32). Events arrive from `ProcessStatePublisher`: one update per stdout line, and a 2-second timer poll that carries the last line plus the true alive state (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:66-71, 83-93).

## Behavior notes

1. Event set: `EncodingLine`, `ErrorLine` (carries a `JibriError`), `FinishLine`, `OtherLine`, and `FfmpegExited` (line plus optional error) (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt:24-36).
2. `toFfmpegEvent` combines the parsed line type with `ffmpegStillRunning` (FfmpegStatusStateMachine.kt:44-67):
   - ENCODING line + running -> `EncodingLine`; ENCODING + not running -> `FfmpegExited(line, QuitUnexpectedly(line))`. A normal last line plus a dead process means an unexpected quit.
   - UNKNOWN line follows the same rule (FfmpegStatusStateMachine.kt:53-59).
   - FINISHED line -> `FinishLine` regardless of aliveness (FfmpegStatusStateMachine.kt:61).
   - ERROR line -> `ErrorLine(error)` regardless of aliveness (FfmpegStatusStateMachine.kt:63-66). A detected error line wins even if ffmpeg then dies.
3. Transition table (FfmpegStatusStateMachine.kt:75-125):
   - `StartingUp`: EncodingLine -> `Running`; ErrorLine -> `Error(error)`; FinishLine -> `Finished`; OtherLine -> stay; FfmpegExited -> `Error(error)` when the event carries an error, else `Finished` (FfmpegStatusStateMachine.kt:88-92).
   - `Running`: identical, except EncodingLine stays in `Running` (FfmpegStatusStateMachine.kt:96-98).
   - `Error` and `Finished` are terminal: every event is swallowed (FfmpegStatusStateMachine.kt:115-125).
4. `onTransition` throws on an invalid transition and notifies handlers only when the from-state and to-state classes differ; self-transitions never notify (FfmpegStatusStateMachine.kt:127-134).
5. `ProcessFailedToStart` bypasses the parser: the capturer injects `ErrorLine(FfmpegFailedToStart)` directly (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:142-146).
6. The stop path depends on signal classification: jibri stops ffmpeg with signal 2, and a line `Exiting ... signal 2` parses as FINISHED, so a clean stop lands in `Finished` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt:96-102; stop at jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:90-109).
7. A line-output update always claims `ProcessRunning` even if the process just died; only the timer poll reports the true state with the last line. This avoids reacting to a stale "normal" line as if the process were alive (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:60-71, comment 63-70).

## Rust design

Drop the `com.tinder.StateMachine` crate. Use plain enums and one function.

- `enum FfmpegEvent { EncodingLine(String), ErrorLine(JibriError), FinishLine(String), OtherLine(String), Exited { line: String, error: Option<JibriError> } }`.
- `enum ComponentState { StartingUp, Running, Error(JibriError), Finished }` shared with the recorder status manager (mirrors jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:20-30).
- `fn transition(&mut self, event: FfmpegEvent) -> Option<(ComponentState, ComponentState)>`. It returns `Some((from, to))` only for class-changing transitions, so the caller's notify rule is fact 4 by construction. Terminal states return `None` for every event.
- `fn to_ffmpeg_event(status: FfmpegOutputStatus, still_running: bool) -> FfmpegEvent` ports the `toFfmpegEvent` extension exactly (fact 2).
- Ownership: the capturer task owns the machine. Single-task access, no lock. State changes publish through a `tokio::sync::watch` channel to the status manager, which replaces the listener list of `NotifyingStateMachine`.
- All five error kinds (`FfmpegFailedToStart`, `FfmpegUnexpectedSignal`, `BadRtmpUrl`, `BrokenPipe`, `QuitUnexpectedly`) come from one `JibriError` enum; see [jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt] and [jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt].

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist answers (docs/10-performance-playbook.md#5): event rate is one event per ffmpeg stdout line plus one timer poll per 2 s (ProcessStatePublisher.kt:66, 83-93) — not a data path. Allocations: a few short strings per event; irreducible because the line is the payload. Copies: one line per event. Locks: none, single owner. Syscalls: none here; the child stdout read lives in the subprocess module. At 10x scale nothing changes; ffmpeg writes a few status lines per second.

## Tests and fixtures

No upstream test targets this file (nothing under reference/jibri/src/test/kotlin matches `FfmpegStatusStateMachine`). Reason tests_to_port is empty: cover the port with a new exhaustive table test over the transition matrix in fact 3 plus the event mapping in fact 2. `FfmpegCapturerTest.kt` (a separate worklist item) exercises the machine end to end through the capturer. Fixtures: sample ffmpeg output lines live with the OutputParser record; add one event-sequence fixture (encoding lines, then exit) for the machine.

## Open questions

1. Exact `FfmpegCapturerTest.kt` coverage of the machine is unverified until that record is written; re-check when porting the capturer. resolved: see analysis/records/jibri/src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturerTest.md (corpus complete)

## 