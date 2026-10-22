---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/TeeLogicTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/TeeLogicTest.kt
lang: kt
loc: 114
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt]]"
---

## Purpose

Unit test for `TeeLogic` and `Tee`, the stdout fan-out used by every subprocess (jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt). The file holds two specs: `TeeLogicTest` for branch and EOF semantics, `TeeTest` for pump stop.

## In the system

The test drives one `PipedOutputStream` into the tee byte by byte and reads branches through buffered readers (jibri:src/test/kotlin/org/jitsi/jibri/util/TeeLogicTest.kt:34-47). `IsolationMode.InstancePerLeaf` gives each test a fresh tee (TeeLogicTest.kt:32, 95).

## Behavior notes

What the tests prove (each cites TeeLogicTest.kt):

1. A branch receives all data written after its creation ("hello, world") (TeeLogicTest.kt:50-58).
2. A branch created after some data misses that data; it sees only later lines ("goodbye, world") (TeeLogicTest.kt:59-67). This start-at-join-point semantics is the contract `getOutput()` depends on.
3. Reading after the source closes throws `EndOfStreamException` (TeeLogicTest.kt:69-75).
4. EOF closes every existing branch: both readers return null (TeeLogicTest.kt:76-89).
5. `Tee.stop()` closes downstream readers: `branch.read()` returns -1. The test sets a 5 s timeout because an unclosed stream would block the read forever; the comment says the timeout is the real guard (TeeLogicTest.kt:93-114).

Vector extracts worth porting: the two-line split "hello, world"/"goodbye, world" across branch creation, the two-branch EOF case, and the stop-then-read-returns--1 case with its 5 s bound.

## Rust design

Port to `crates/recorder` against the line-channel fan-out designed in [jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt]. Re-express the vectors: a late subscriber gets an `mpsc::Receiver` that only sees post-subscription lines; EOF closes all senders so receivers return `None`; keep a bounded `tokio::time::timeout` around the stop test to preserve fact 5's stall guard.

## Performance opportunities

none applies. Test-only file; no data path.

## Tests and fixtures

`tests_to_port` is empty because this file is the test; decision: port means porting this file. Rust test target: `crates/recorder::util::tee` unit tests. No fixtures.

## Open questions

none.
