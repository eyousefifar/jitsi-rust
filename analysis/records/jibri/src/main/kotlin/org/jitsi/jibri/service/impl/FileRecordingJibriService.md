---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt
lang: kt
loc: 277
kind: source
priority: 1
target: recorder
subsystem: recorder.service.impl
status: done
decision: port
risk: high
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, serde, serde_json, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt"]
fixtures_needed: ["recorder/session-lifecycle/", "recorder/metadata-json/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceFinalizer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/FileSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/FileUtils.kt]]"
---
## Purpose

`FileRecordingJibriService` joins a web call as the hidden recorder, captures its audio and video with ffmpeg, writes them to a file, writes a metadata file, and runs the finalize script (jibri:.../service/impl/FileRecordingJibriService.kt:103-107). It is the recorder crate's central orchestration point: capture + browser + sink + finalize.

## In the system

Only `JibriManager.startFileRecording` constructs it, after request validation and screen preparation, with a `FileRecordingParams` assembled from the request and config (jibri:.../JibriManager.kt:170-201). It extends `StatefulJibriService`, which attaches the `JibriServiceStateMachine` and forwards subcomponent states to the manager (StatefulJibriService.kt:26-48). The manager adds the status handler which stops the service on Error/Finished, publishes BUSY/IDLE around it, and enforces the usage timeout (JibriManager.kt:254-305, 310-341). The upload/storage side (drive, s3) is not part of this file; it comes in later batches.

## Behavior notes

1. Construction: builds an `FfmpegCapturer` with the capture resolution handed over from the manager's screen preparation (lines 121, 190, JibriManager.kt:187), and a `JibriSelenium` whose extra check list contains the tile-size check wired to the `tileSizeMismatch` metric when the profile has a tile layout (lines 122-129; RecordingParams.kt:72-76).
2. Session directory: `recordingsDirectory`/`sanitizeSessionId(sessionId)`; sanitize replaces every character outside `[a-zA-Z0-9_-]` with `_` (lines 150-159). The sink is a `FileSink` in that directory named after the call (lines 163-166; sink truncates the call name to fit a max filename, jibri:.../sink/impl/FileSink.kt:35-39).
3. Config: `jibri.recording.recordings-directory` and `jibri.recording.finalize-script` with legacy fallbacks (lines 135-144; reference.conf:23, 25). Defaults: `/tmp/recordings` and a placeholder finalize path.
4. The injected `jibriServiceFinalizer` constructor parameter is always overwritten in init by a `JibriServiceFinalizeCommandRunner` over `[finalizeScriptPath, sessionRecordingDirectory]` (lines 114, 171-177). The parameter is effectively dead.
5. `start()` is defensive about the directory first: creation failure publishes `ErrorCreatingRecordingsDirectory`; non-writability publishes `RecordingsDirectoryNotWritable`; both are SYSTEM-scope errors which mark jibri unhealthy via the manager (lines 180-189, 275-277; ComponentStates.kt:36-46; JibriManager.kt:267-273).
6. Join URL: `RECORDING_URL_OPTIONS + extraUrlParams + profile.urlParams()` (lines 191-197; the recorder-mode options are at jibri:.../selenium/JibriSelenium.kt:157-165, e.g. `config.iAmRecorder=true`, `config.disableInitialGUM=true`).
7. The capture chain waits for Selenium to reach `Running` through a `whenever(...).transitionsTo` temporary handler, then sets presence fields (`session_id`, `mode=file`), forces tile view when the profile asks for one (a failed `setTileView` only logs), and starts the capturer (lines 199-216; helper at jibri:.../util/StateUtils.kt:35-60). Any throwable in that block publishes `ErrorSettingPresenceFields` (session scope, Errors.kt:26).
8. `stop()` order: capturer first, then Selenium quit, then finalize — except when nothing was recorded (lines 219-237).
9. If the sink file does not exist, stop deletes the session directory (best effort), leaves the call, and returns early: no metadata file and no finalize script (lines 224-237).
10. The participants list comes from Selenium; a failure logs and proceeds with an empty list so the metadata file still gets written (lines 239-248).
11. `metadata.json` is written into the session directory when writable, with `CREATE`/`TRUNCATE_EXISTING` (lines 250-265). The `RecordingMetadata` shape is `meeting_url`, `participants`, plus `additionalMetadata` flattened to the top level via `@JsonAnyGetter` (lines 87-101). A write failure publishes `CouldntWriteMeetingMetadata` (SYSTEM scope); a non-writable directory only logs (lines 266-268).
12. The finalize script runs last, after the browser quits, and blocks until done (lines 269-271; runner at JibriServiceFinalizeCommandRunner.kt:38-60).
13. Error constants at the bottom are all `ErrorScope.SYSTEM` (lines 275-277), so each one both stops the session and marks the instance unhealthy (JibriManager.kt:267-273).

## Rust design

A `FileRecordingSession` task in `crates/recorder/src/service/file_recording.rs`, driven by messages from the manager (docs/07#4 runtime model). Structure:

- `struct FileRecordingParams { call_params, session_id, call_login, additional_metadata: Option<serde_json::Map>, profile: Option<RecordingProfile>, capture_resolution: Option<Resolution> }` — a faithful port of lines 55-82.
- Lifecycle as one async state machine mirroring facts 5-12: `prepare_dir -> join_call -> wait Running (via the session's status mpsc) -> presence + tile view + capturer.start -> (external stop or subcomponent error) -> stop sequence`. `stop()` becomes an explicit `shutdown()` method; the capturer is a child process handle (`tokio::process`), Selenium a browser-session handle; both are terminated in fact-8 order.
- Metadata serialization with serde: `#[serde(rename = "meeting_url")]` plus `#[serde(flatten)]` for `additional_metadata`, reproducing the `@JsonAnyGetter` top-level flattening (fact 11). Fixture `recorder/metadata-json/` pins the exact JSON.
- Errors map to `ComponentState::Error` with the same SYSTEM/SESSION scopes; the manager health semantics live in the JibriManager record.
- Directory and filename rules (fact 2, sink truncation) port exactly; they are operator-visible.

Ownership change, safe by construction: upstream coordinates through synchronous status callbacks and a temporary-handler helper (fact 7). The port replaces it with the session task awaiting the status channel — no temporary-handler bookkeeping, no reentrancy. Observable behavior (what runs when) is unchanged.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Stream metadata write and log output instead of buffering whole structures | Marginal; removes a full in-memory JSON buffer per session | low | Checklist items 1-2 (docs/10#5): once per session, so this is hygiene, not speed |

Everything else is deliberately not optimized: the heavy work is ffmpeg (a separate process) and Chrome. The Rust session task must add zero per-frame work; media never flows through this code. What breaks first at 10x scale (many sequential sessions): the finalize script and directory IO, not this file.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt`, which drives start/stop with fake selenium/capturer/sink doubles. Required fixtures: `recorder/session-lifecycle/` — the state sequence selenium Running -> capturer Running -> Finished, and the nothing-recorded early-stop path (fact 9); `recorder/metadata-json/` — a `metadata.json` example with flattened additional metadata (fact 11). Risk is high because a wrong stop order loses recordings; the fixtures are the gate.

## Open questions

1. `FfmpegCapturer.start(sink)` argument construction (the ffmpeg command line) is a separate record; confirm the sink handoff shape when porting capture. Currently unverified here. blocked: needs live capture or deployment survey — not statically answerable
2. Whether `stop()` can run concurrently with the `whenever(Running)` callback still pending (start interrupted before Running). Upstream has no visible guard; the port's single-task ownership makes the question moot but the upstream race is unverified. blocked: not answerable from the corpus; needs port-time verification

## 