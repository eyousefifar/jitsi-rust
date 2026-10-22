---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt
lang: kt
loc: 300
kind: test
priority: 2
target: recorder
subsystem: recorder.service.impl
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tempfile]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt]]"
  - "[[jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt]]"
---

## Purpose

Lifecycle test for `FileRecordingJibriService` on an in-memory filesystem. It pins the start chain (directory, join, capturer, status), the stop chain (finalize, cleanup), tiled recordings, and sessionId sanitization.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]. Selenium, capturer, and process factory are MockK mocks; a `CapturerMockHelper` replays `ComponentState` events into the service (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:56-91, 273-300). All paths live in a `MemoryFileSystemBuilder` Linux image (:56, 67).

## Behavior notes

1. An unwritable recordings directory (perms `r--r--r--`) makes `start()` publish exactly one `ComponentState.Error(ErrorCreatingRecordingsDirectory)` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:94-109).
2. A healthy start creates `<recordingsDir>/<sessionId>`, joins the call, starts the capturer with a sink path under the recordings dir containing the call name, and publishes exactly one `Running`; a join failure (`FailedToJoinCall`) or capturer failure (`FfmpegFailedToStart`) publishes `Error` instead (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:110-159).
3. Stop with no media file: no finalize process runs, the session directory is deleted, and selenium is still told to leave the call. Stop with a media file: participants are read, `metadata.json` is written into the session dir, and the finalize process runs (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:171-207).
4. A tiled recording sets tile view on join and reports no tile-size mismatch metric at join time; a sessionId like `foo&bar/baz` is sanitized to `foo_bar_baz` for the directory name (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:230-264).

## Rust design

Port into `crates/recorder::service::file_recording` integration tests. Swap the memory filesystem for `tempfile::TempDir` plus Unix permission bits (fact 1 needs an unwritable dir). Drive the capturer/selenium seams through traits with test fakes that emit `ComponentState` events, mirroring `CapturerMockHelper`. Assert status lists, file existence, and the finalize-process invocation list.

## Performance opportunities

None applies. Lifecycle test over mocked IO; no data path.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service::file_recording` test module. Needed fixture capability, not wire data: a fake finalize process harness and POSIX-permission control in the temp dir. The `metadata.json` content shape is worth capturing as a fixture when first ported.

## Open questions

none.
