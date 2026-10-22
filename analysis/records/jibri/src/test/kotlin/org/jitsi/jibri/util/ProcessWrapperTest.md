---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt
lang: kt
loc: 205
kind: test
priority: 2
target: recorder
subsystem: recorder.subprocess
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, nix, mockall]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
---

## Purpose

Unit test for `ProcessWrapper` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt). It pins the subprocess lifecycle contract: output tee independence, the most-recent-line tail, delegation to the wrapped `Process`, and the stop/stopAndWaitFor/destroyForciblyAndWaitFor semantics.

## In the system

It is the only test of the process-control primitive that supervises ffmpeg and pjsua. The test replaces the JVM `Process` with a mockk mock and wires real `PipedInputStream`/`PipedOutputStream` pairs for output (jibri:src/test/kotlin/org/jitsi/jibri/util/ProcessWrapperTest.kt:41-71). The injected `processStarter` and `ProcessStopper` lambda mirror the production hooks (ProcessWrapperTest.kt:60-70). Run with `IsolationMode.InstancePerLeaf` (ProcessWrapperTest.kt:39).

## Behavior notes

What the tests prove (each cites ProcessWrapperTest.kt):

1. `getOutput()` returns independent streams: two readers both see "hello" written once (ProcessWrapperTest.kt:74-85).
2. `getMostRecentLine()` returns "" before any output (ProcessWrapperTest.kt:87-89), then the first line (ProcessWrapperTest.kt:91-95), then the latest line "goodbye" (ProcessWrapperTest.kt:97-102). Assertions use a 5 s `within` window, so the tail is asynchronous (ProcessWrapperTest.kt:92-94, ProcessWrapperTest.kt:99-101).
3. `isAlive` delegates to the wrapped process, both false and true cases (ProcessWrapperTest.kt:104-113).
4. `exitValue` returns the child exit code (ProcessWrapperTest.kt:42 in the vector) and throws `IllegalThreadStateException` while the child runs (ProcessWrapperTest.kt:114-129).
5. `waitFor()`, `waitFor(timeout, unit)`, and `destroyForcibly()` delegate verbatim to the wrapped process (ProcessWrapperTest.kt:130-147).
6. `stop()` invokes the injected stopper with the child pid (ProcessWrapperTest.kt:12345 in the vector) (ProcessWrapperTest.kt:148-152). IOException and RuntimeException from the stopper both propagate out of `stop()` (ProcessWrapperTest.kt:153-167).
7. `stopAndWaitFor(ProcessWrapperTest.kt:10 s)` returns true on success and false when the stopper throws IOException or RuntimeException; it never propagates (ProcessWrapperTest.kt:168-188).
8. `destroyForciblyAndWaitFor(ProcessWrapperTest.kt:10 s)` returns the wait result: true, false when `waitFor` returns false, and false when `waitFor` throws InterruptedException (ProcessWrapperTest.kt:189-203).

Vector extracts worth porting: pid 12345, exit code 42, lines "hello" then "goodbye", the 5 s tail window, and the 10 s stopAndWaitFor/destroyForciblyAndWaitFor timeouts.

## Rust design

Port to `crates/recorder` as `#[tokio::test]` unit tests next to the `Subprocess` type designed in [jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]. Replace the JVM `Process` mock with a real child (`/bin/cat` or a shell echo loop) driven through piped stdin; that tests the pump more honestly than a mock. Keep the injection points (starter, stopper) so the stopper-throws vectors stay table-driven.

## Performance opportunities

none applies. A test file runs once in CI; nothing here sits on a data path (docs/10-performance-playbook.md#5 item 5 does not apply).

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; decision: port means porting this file. Rust test target: `crates/recorder::subprocess::tests` (the module designed in the ProcessWrapper record). No fixtures: the piped-stream vectors are rebuilt in code.

## Open questions

none.
