---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt
lang: kt
loc: 159
kind: source
priority: 1
target: recorder
subsystem: service.impl
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: [RTMP, "jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/impl/StreamSink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sink/Sink.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/Capturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/StartRequestValidator.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/RecordingParams.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/metrics/JibriMetrics.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt]]"
---
## Purpose

Joins a call with Chrome, captures its audio and video with ffmpeg, and pushes the stream to an RTMP URL (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt:86-89). This is the YouTube-live and generic-RTMP live-stream path.

## In the system

`JibriManager.startStreaming` validates the request (`StartRequestValidator` including `RtmpUrlValidator`), resolves the recording profile, prepares the screen for the profile canvas, and constructs the service with `recordingProfile` and `captureResolution` filled in (jibri:.../JibriManager.kt:210-227). Both API layers build `StreamingParams` and reuse this file's helpers: a bare stream key becomes `$YOUTUBE_URL/$key` (line 38) when it is not already a full RTMP URL (lines 41-42; HttpApi.kt:231, XmppApi.kt:452-455). The class extends `StatefulJibriService` (line 95); the sink is a `StreamSink` (line 111) whose `path` is the ffmpeg output URL (FfmpegCapturer.kt:87-117).

## Behavior notes

1. `StreamingParams` carries the call, session id, XMPP login, `rtmpUrl`, optional `viewingUrl`, optional `recordingParams`, and the manager-filled `recordingProfile` and `captureResolution` (jibri:.../StreamingJibriService.kt:47-83).
2. The service adds `session_id` to its log context at construction (lines 96-98).
3. The tile-size check is attached only when the profile asks for one; on mismatch it bumps a metric (lines 101-108; RecordingParams.kt:72, JibriMetrics.md).
4. `start()` joins the call with `RECORDING_URL_OPTIONS + extraUrlParams + profile.urlParams()` and the login params (lines 117-125; `RECORDING_URL_OPTIONS` at JibriSelenium.kt:157-169, a hard-coded client contract).
5. When selenium reaches `Running`, it sets presence properties: `session_id`, `mode=STREAM`, and `live-stream-view-url` when a viewing URL was given; failure only logs (lines 127-139).
6. When the profile requests tiles, it calls `setTileView(true)`; failure only logs (lines 140-142).
7. Then it starts the capturer against the sink (line 143). ffmpeg writes to `sink.path`, the RTMP URL (FfmpegCapturer.kt:113-117).
8. Any throwable in the Running callback publishes `ComponentState.Error(ErrorSettingPresenceFields)` (lines 144-147; Errors.kt:26), which the state machine turns into a service error.
9. `stop()` stops ffmpeg first, then quits the browser (lines 151-158). The order matters: the RTMP stream must end before the captured content disappears.
10. The `whenever(Running)` one-shot handler means the capturer never starts if selenium never reaches Running (StateUtils.kt:35-46; lines 127-148).

## Rust design

`struct StreamingService` in `crates/recorder/src/service`, one of the three `JibriService` impls. Fields: `params`, `selenium`, `capturer: FfmpegCapturer`, `sink: StreamSink` (a newtype over `String`). `start()` awaits `selenium.wait_until_running()`, then runs the presence/tile/capture sequence in order, mapping unexpected errors to the session-scope error event (fact 8). This removes the silent no-start hazard of fact 10 while keeping the observable order. `stop()` awaits `capturer.stop()` before `selenium.leave()`. The helpers `YOUTUBE_URL` and `is_rtmp_url` move to the `api` module as shared constants (fact block above), since their only users are the HTTP and XMPP APIs.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Orchestration only; media flows from ffmpeg's memory, not through this file. Checklist items 1-5 measure per-packet costs |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt` (101 loc): it asserts the joined URL includes the profile params (lines 41-54) and the presence/tile behavior with mock collaborators. The Rust tests need the fake-selenium seam; no wire fixture. RTMP itself is exercised end-to-end only at the M7 gate.

## Open questions

1. `viewingUrl` reaches presence but nothing else in this file; confirm no other consumer exists when porting the presence writer (fact 5). Currently unverified beyond this file. blocked: not answerable from the corpus; needs port-time verification

## 