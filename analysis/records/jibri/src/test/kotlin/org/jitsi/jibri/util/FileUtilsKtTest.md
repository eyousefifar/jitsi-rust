---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt
lang: kt
loc: 86
kind: test
priority: 2
target: recorder
subsystem: recorder.util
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt]]"
---

## Purpose

Pins `createIfDoesNotExist`: it creates single and nested directories, returns true when the directory already exists, and returns false instead of throwing when a parent denies write permission.

## In the system

`createIfDoesNotExist` lives in [[jibri:src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt]]; this spec is its only test (the worklist gives it `test_of: null`). The spec runs on an in-memory filesystem and sets a parent to `r--r--r--` to force the failure path (jibri:src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt:31-50, 72-74).

## Behavior notes

1. Creating a plain directory and a nested path returns true and the path exists (jibri:src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt:54-64).
2. An existing directory also returns true — absence of change is success (jibri:src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt:65-70).
3. Under a parent with only read permission, both a single new dir and nested dirs return false, no exception (jibri:src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt:72-83).

## Rust design

Port into the `crates/recorder` util tests. `std::fs::create_dir_all` returns `Ok` for existing dirs (fact 2 free) and `Err` on permission denial (fact 3 maps to `is_ok()`); the port must keep the boolean-unwrapping semantic so callers like FileRecordingJibriService keep their `ErrorCreatingRecordingsDirectory` path.

## Performance opportunities

None applies. One set of syscalls per session start.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder` util test module using `tempfile::TempDir` plus a `chmod 0o444` parent for fact 3.

## Open questions

none.
