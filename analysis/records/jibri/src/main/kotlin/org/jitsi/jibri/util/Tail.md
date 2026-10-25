---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/Tail.kt
lang: kt
loc: 95
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/TailLogicTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt]]"
---
## Purpose

`Tail` keeps the most recent line of an infinite stream available to readers. `PublishingTail` additionally invokes a callback per line. Both wrap `TailLogic`, which owns the reader and the `mostRecentLine` field (jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt:25-39).

## In the system

`ProcessWrapper` builds one `Tail` over the process stdout and exposes `getMostRecentLine` for error reports (ProcessWrapper.kt:70-71, 146). Tests inject `PublishingTail` constructors through `LoggingUtils.createPublishingTail` (LoggingUtils.kt:30). `OutputParser` reads `getMostRecentLine` to attach context to pjsua failures (sipgateway/pjsua/util/OutputParser.kt:27).

## Behavior notes

1. `TailLogic.readLine()` overwrites `mostRecentLine`; the field is `@Volatile` so readers see the latest write (Tail.kt:34-38).
2. At EOF, `readLine()` returns null and it is assigned into the non-null-typed field (Kotlin platform type), so `mostRecentLine` becomes null after EOF; the Kotlin type does not protect callers (Tail.kt:34-38). The unit test only covers pre-EOF reads (TailLogicTest.kt:43-61).
3. `Tail` submits a `while (true)` loop on `TaskPools.ioPool` that blocks on `readLine`; `stop()` cancels with interrupt (Tail.kt:54-64). After EOF the loop spins hot on immediate null returns until cancelled, because nothing stops it on EOF (Tail.kt:56-59).
4. `PublishingTail` runs the same loop and calls `onOutput(mostRecentLine)` per line (Tail.kt:78-89).
5. `ProcessWrapper` deliberately never stops the tail: it should drain the stream to EOF after process death so late lines land in logs (ProcessWrapper.kt:99-105).

## Rust design

One `tokio::spawn`ed task per stream: `tokio::io::BufReader::lines()` over the child's stdout. `most_recent_line` lives in a `tokio::sync::watch<Option<String>>` (fixes fact 2: EOF is `None`, never a null in a non-null slot). `PublishingTail` is a second consumer of the same `lines()` stream via a per-branch channel; see the Tee record for fan-out. The task ends on `None` (EOF), which removes fact 3's busy spin while preserving fact 5 (drain to EOF). `stop()` maps to aborting the task handle; `ProcessWrapper` will simply not call it, as upstream.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Async task instead of a dedicated blocked thread per stream | Two parked threads per subprocess (tail + tee) become zero-thread async tasks | low | Checklist item 3: jibri runs chrome, ffmpeg, and pjsua per session; thread-per-stream is pure idle cost at 10x sessions |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/TailLogicTest.kt` (TailLogicTest.kt:25-61): empty initial value, single line, latest line wins. Port against an in-memory async reader; add an EOF case for the `Option<String>` design. No fixtures.

## Open questions

1. Which tests rely on `LoggingUtils.createPublishingTail` injection (LoggingUtilsKtTest.kt exists); confirm when writing that record. blocked: not answerable from the corpus; needs port-time verification

## 