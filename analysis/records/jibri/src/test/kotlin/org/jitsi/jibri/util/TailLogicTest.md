---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/TailLogicTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/TailLogicTest.kt
lang: kt
loc: 67
kind: test
priority: 2
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
---

## Purpose

Unit test for `TailLogic`, the reader loop that keeps the most recent line of a stream (jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt:25-39). Three assertions cover the whole observable contract.

## In the system

The test feeds a `PipedInputStream`/`PipedOutputStream` pair and drives `TailLogic.readLine()` synchronously (jibri:src/test/kotlin/org/jitsi/jibri/util/TailLogicTest.kt:37-42). Its helper `writeLine` writes one byte at a time and appends the missing newline (TailLogicTest.kt:30-35).

## Behavior notes

What the tests prove (each cites TailLogicTest.kt):

1. `mostRecentLine` equals "" before any read (TailLogicTest.kt:43-47).
2. After one write and one `readLine()`, it equals that line ("hello, world") (TailLogicTest.kt:49-54).
3. After multiple lines, it equals the most recent one ("goodbye, world"); earlier lines are not kept (TailLogicTest.kt:56-64).

Vector extracts worth porting: the two-line sequence "hello, world" then "goodbye, world", and the byte-at-a-time write pattern that exercises partial-line buffering.

## Rust design

Port to `crates/recorder` next to the tail designed in [jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]: a `tokio::io::BufReader::lines()` loop over an in-memory `Cursor` or duplex stream, asserting the `watch<Option<String>>` value after each read. Add the EOF case (`None` after stream end) that upstream lacks, per the source record's Rust design.

## Performance opportunities

none applies. Test-only file; no data path.

## Tests and fixtures

`tests_to_port` is empty because this file is the test; decision: port means porting this file. Rust test target: `crates/recorder::util::tail` unit tests. No fixtures.

## Open questions

none.
