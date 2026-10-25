---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/Tee.kt
lang: kt
loc: 111
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/TeeLogicTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
---
## Purpose

`Tee` mirrors one process's stdout to any number of independent readers created after the mirror started. `TeeLogic` holds the read loop; `Tee` wraps it with a pump task (jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt:33-42).

## In the system

`ProcessWrapper` is the only direct user: it tees the process stdout so each `getOutput()` caller gets an independent stream (ProcessWrapper.kt:60-65, 89-93, 144). Its own `Tail` takes one branch (ProcessWrapper.kt:92). `ProcessStatePublisher` adds a `PublishingTail` branch to log every line (ProcessStatePublisher.kt:56; created via LoggingUtils.kt:30). `JibriSubprocess` and `LoggingUtils` read branches with buffered readers to dump output (JibriSubprocess.kt:58; LoggingUtils.kt:38).

## Behavior notes

1. `read()` reads one character at a time from the wrapped reader and writes it to every branch (Tee.kt:55-63).
2. A branch sees only data read after its creation (Tee.kt:33-42, 81-86).
3. On EOF, all branches are closed and `EndOfStreamException` is thrown so the caller stops reading (Tee.kt:29, 55-63).
4. `close()` closes branches early; reading afterwards throws `IOException` while branches remain (Tee.kt:65-74).
5. `addBranch` returns a JDK pipe pair: writes block when the pipe's fixed buffer is full, so one stalled branch reader stalls the pump and every branch (Tee.kt:81-86; JDK `PipedInputStream` blocking semantics; buffer size not in reference/ — unverified).
6. The pump runs `while (true) { read() }` on `TaskPools.ioPool`; `stop()` cancels it and closes branches (Tee.kt:97-110).
7. Non-ASCII output is mangled: `reader.read()` returns a decoded char, and `write(c)` writes its low 8 bits (Tee.kt:55-63). Invisible for the ASCII process logs jibri consumes.
8. `ProcessWrapper` never stops the tee; it drains to EOF after process death (ProcessWrapper.kt:99-105).

## Rust design

A line-oriented fan-out: one reader task owns the child's stdout, reads with a `BufReader`, and sends each line to per-branch `tokio::sync::mpsc` channels (bounded, e.g. 256 lines). Backpressure semantics stay upstream-shaped (fact 5): a slow branch fills its channel and stalls the reader, which all branches share. Branches get `Receiver`s instead of `InputStream`s; the ffmpeg parser consumes lines directly. EOF closes all branch senders; receivers then return `None` (fact 3). Keep byte-level tee only if a byte-oriented branch appears; none exists today.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Buffered reads and chunk fan-out instead of one char per call with a write per branch | Orders of magnitude fewer wakeups and copies on chatty ffmpeg output | low | Checklist items 1 and 4: upstream does two function calls per character per branch; an 8 KiB read loop does one per chunk |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/TeeLogicTest.kt` (TeeLogicTest.kt:52-104): branch receives data after creation, late branch sees nothing, EOF closes branches and throws, and the close-after-EOF timeout case. Re-express against line channels; keep the timeout test (it guards the stall of fact 5). No wire fixtures.

## Open questions

1. Whether the branch readers in `JibriSubprocess` and `LoggingUtils` depend on byte-level chunking or are line-oriented; confirm when porting those records ([jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]). blocked: not answerable from the corpus; needs port-time verification

## 