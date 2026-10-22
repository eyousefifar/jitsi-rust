---
id: jibri:src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt
lang: kt
loc: 58
kind: test
priority: 2
target: recorder
subsystem: sink
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tempfile]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
---

## Purpose

Pins `FileSink` path construction: the recorded file lives under the recordings directory and contains the call name, and very long call names are truncated to a fixed maximum filename length.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt]]. The spec builds a `FileSink` on an in-memory filesystem (jibri:src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt:31-47).

## Behavior notes

1. `FileSink(/tmp/xxx, "callname")` produces a path starting with `/tmp/xxx` and containing `callname` (jibri:src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt:34-40).
2. A 200-character call name yields a filename of exactly `FileSink.MAX_FILENAME_LENGTH` = 125 characters (jibri:src/test/kotlin/org/jitsi/jibri/sink/impl/FileSinkTest.kt:41-47; jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt:47, 39).

## Rust design

Port into `crates/recorder::sink` tests. The source truncates via `callName.take(MAX - suffix.length) + suffix` (FileSink.kt:39); port that arithmetic and test that a 200-char name plus the `.mkv` suffix still totals 125 bytes. Use `PathBuf` string checks for fact 1.

## Performance opportunities

None applies. One string build per session.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::sink` test module. No fixtures; the 200-char random name is generated in-test.

## Open questions

none.
