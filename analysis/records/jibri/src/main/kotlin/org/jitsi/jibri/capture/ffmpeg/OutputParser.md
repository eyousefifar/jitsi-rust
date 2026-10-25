---
id: jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt
lang: kt
loc: 126
kind: source
priority: 1
target: recorder
subsystem: recorder.capture.ffmpeg
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [regex, once_cell]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt"]
fixtures_needed: ["ffmpeg-output/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/RegexUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
---
## Purpose

Classifies one line of ffmpeg stdout as encoding progress, clean finish, a known error, or unknown. The Rust recorder port supervises ffmpeg as a child process, so these regexes are the exact parse rules for its supervision loop.

## In the system

Only `FfmpegCapturer.onFfmpegProcessUpdate` calls `OutputParser.parse`, once per process-state update, on the most recent output line (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:152). The result feeds `toFfmpegEvent` and the state machine ([jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]). Error statuses carry `FfmpegError` subtypes from [jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt].

## Behavior notes

1. Classification order in `parse` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt:93-124): exited-line regex, then encoding-line regex, then the error map in insertion order (`BAD_RTMP_URL`, then `BROKEN_PIPE`), else UNKNOWN.
2. Exact patterns (OutputParser.kt:68-88; constants from jibri:src/main/kotlin/org/jitsi/jibri/util/RegexUtils.kt:22 (ONE_OR_MORE_DIGITS) and :30-34 (SPACE/NON_SPACE classes)):
   - Exited: `Exiting.*signal\s*(\d+).*` and captures the signal number.
   - Encoding: `(\s*(\S+)\s*=\s*(\S+))+\s*` — one or more `name=value` fields with optional spaces around `=` and at the end.
   - Bad RTMP URL: `rtmp://.*Input/output error`.
   - Broken pipe: `.*Broken pipe.*`.
3. Java `Pattern.matcher(...).matches()` anchors both ends. The Rust port must use full-line matching, not `is_match` substring search. This is load-bearing for every rule above.
4. Signal 2 means FINISHED (jibri sends SIGINT to stop ffmpeg via ProcessWrapper.kt:49; the 10 s graceful wait is JibriSubprocess.kt:90-96). Any other signal produces `FfmpegUnexpectedSignalStatus` with SESSION scope (OutputParser.kt:96-103; Errors.kt:24).
5. The encoding rule only classifies; the commented-out field extraction never runs, and no field values are used (OutputParser.kt:105-115).
6. Error statuses are SESSION scope; `BadRtmpUrl` alone overrides `shouldRetry` to false (Errors.kt:23-29).
7. `FfmpegOutputStatus` carries `lineType` and `detail` (the full line); `FfmpegErrorStatus` adds the `JibriError` and forces ERROR type (OutputParser.kt:34-53).
8. Every pattern is recompiled inside `parse` on every call (OutputParser.kt:95, 105, 118).

## Rust design

- `enum OutputLineClassification { Unknown, Encoding, Finished, Error }` and `struct FfmpegOutputStatus { line_type, detail: String, error: Option<FfmpegErrorKind> }`. Replace the two-class Kotlin hierarchy with one struct plus an error enum (`BadRtmpUrl`, `BrokenPipe`, `UnexpectedSignal`, `QuitUnexpectedly`, `FailedToStart`) shared with the state machine record.
- `fn parse(line: &str) -> FfmpegOutputStatus` with the four regexes in `once_cell::sync::Lazy` statics (fixes fact 8; changes no behavior).
- Anchor every pattern for full-line semantics (fact 3), e.g. wrap as `^...$` and keep greedy `.*` inside. Keep the rule order and map order identical to fact 1.
- A port decision to record: the encoding regex is quadratic-safe here because lines are short; keep it as written for parity rather than hand-rolling a field scanner.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Compile the four regexes once (Lazy statics) instead of per call (OutputParser.kt:95, 105, 118) | Removes regex compilation from every process-state update; parse becomes a few microseconds | low | Checklist items 1 and 6: the supervisor parses one line per update and per 2 s tick; compilation is pure repeated waste |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/capture/ffmpeg/executor/OutputParserTest.kt` wholesale. It pins all seven cases: encoding line, warning line ("Past duration 0.622368 too large" -> UNKNOWN), bad RTMP URL, broken pipe, unexpected signal 15 -> error SESSION scope, expected signal 2 -> FINISHED, and an unknown line (OutputParserTest.kt:36-109). Fixtures (`ffmpeg-output/`): the same seven literal lines, reused by the state machine record's sequence fixture.

## Open questions

1. Whether ffmpeg writes these lines to stdout or stderr in all supported versions is unverified. Upstream reads `process.getOutput()` (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:58), i.e. stdout only. The Rust port must merge child stderr into the parsed stream or lose error lines; resolve by testing against the pinned ffmpeg build. blocked: testing against the pinned ffmpeg build — not answerable statically in this pass

## 