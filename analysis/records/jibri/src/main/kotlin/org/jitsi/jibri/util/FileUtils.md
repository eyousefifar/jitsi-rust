---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt
lang: kt
loc: 33
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
---

## Purpose

One function, `createIfDoesNotExist(path, logger)`: create a directory (with parents) if absent, log and return false on failure, true otherwise (jibri:src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt:23-33).

## In the system

`FileRecordingJibriService.start` calls it for the session recording directory and aborts startup with an error when it returns false (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:181). That is the only caller.

## Behavior notes

1. Existence check then create: `Files.exists` guard, then `Files.createDirectories` which creates all missing parents (FileUtils.kt:24-26).
2. Returns true when the directory already exists; there is no check that the existing path is a directory (FileUtils.kt:24-32). A file at that path makes `createDirectories` throw, which is caught.
3. Any exception from creation is logged through the optional logger and converted to `false`; no exception escapes (FileUtils.kt:27-30).
4. TOCTOU window: between the existence check and the create, another process could create or remove the path; `createDirectories` tolerates existing dirs, so the window is harmless in practice (FileUtils.kt:24-26). Unverified for concurrent removal.

## Rust design

`pub fn create_dir_if_missing(path: &Path) -> std::io::Result<bool>` or keep the boolean-returning shape with a `tracing` error log, matching upstream semantics: true when present or created, false on error. Use `std::fs::create_dir_all` (recursive, idempotent), dropping the separate exists check; this removes the TOCTOU window and preserves observable behavior (facts 1-3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One syscall cluster per session start, off any hot path.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/FileUtilsKtTest.kt` (in-memory jimfs-based cases: create when missing, success when present, permission-denied failure). The Rust test replaces jimfs with a tempdir; the permission-denied case needs a read-only parent.

## Open questions

none
