---
id: jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt
lang: kt
loc: 49
kind: source
priority: 1
target: recorder
subsystem: sink
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [chrono]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---

## Purpose

Builds the output file path for a recording session: call name plus timestamp, inside the session directory (jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt:28-42). The name is a pure value; the class writes nothing itself.

## In the system

`FileRecordingJibriService` constructs it with the sanitized session directory and the call name, then hands `sink.path` to `capturer.start` (jibri:.../service/impl/FileRecordingJibriService.kt:163-166, 199-209 (capturer.start(sink) at :211)). `FfmpegCapturer` appends the path to the recording command (FfmpegCapturer.kt:89-99). The extension comes from config `jibri.ffmpeg.recording-extension` (FileSink.kt:45).

## Behavior notes

1. The file name is `<callName truncated>_<yyyy-MM-dd-HH-mm-ss>.<extension>` (jibri:.../FileSink.kt:38-39). The timestamp is wall-clock local time at construction.
2. The call name is truncated so the whole name stays at or under `MAX_FILENAME_LENGTH = 125` characters (lines 39, 47). The suffix keeps its full length, so the truncation budget shrinks with the extension length.
3. The comment records the design decision: the max length is hard-coded because the timestamp must always fit too (lines 31-34).
4. `path` is `recordingsDirectory.resolve(filename)` as a string (lines 40-42). The directory must already exist; this class never creates it.

## Rust design

```rust
struct FileSink { path: PathBuf }
impl FileSink { fn new(dir: &Path, call_name: &str, ext: &str, now: DateTime<Local>) -> Self }
```
in `crates/recorder/src/sink`. Take `now` as a parameter so tests pin the timestamp; the production caller passes `Local::now()`. Truncate the call name by UTF-8 chars, mirroring Kotlin's `take` on the string (fact 2); the 125 limit counts characters in both, so byte-vs-char divergence is a test case. Keep the config key `jibri.ffmpeg.recording-extension` (FileSink.kt:45) via the config crate.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One string build per session (checklist items 1-5 are per-packet questions) |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt`: it builds sinks with long call names and asserts the 125-character cap and suffix placement (class at line 28, `IsolationMode.InstancePerLeaf` at line 29). No wire fixture; pass a fixed clock.

## Open questions

none
