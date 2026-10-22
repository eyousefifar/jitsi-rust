---
id: jibri:src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt
lang: kt
loc: 101
kind: test
priority: 2
target: recorder
subsystem: recorder.service.impl
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt]]"
---

## Purpose

Pins how `StreamingJibriService` forwards a `RecordingProfile` to the joined client: the extra call-URL options, tile view, and capturer startup — and that a plain stream changes nothing.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]. The spec captures the `CallUrlInfo` passed to `joinCall` and inspects its `urlParams` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt:54-58).

## Behavior notes

1. With a tile profile, the joined URL gains `config.disableTileEnlargement=true` and `config.maxFullResolutionParticipants=3` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt:61-74).
2. With a tile profile, after selenium joins the service calls `setTileView(true)` and starts the capturer (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt:75-84).
3. Without a profile, the URL params stay untouched and `setTileView` is never called (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/StreamingJibriServiceTest.kt:86-99).

## Rust design

Port into `crates/recorder::service::streaming` tests. Use a fake selenium whose `join_call` records the `CallUrlInfo`; assert on the params list. Keep the vector strings `config.disableTileEnlargement=true` and `config.maxFullResolutionParticipants=3`, and the stream URL `rtmp://example.com/live/key`.

## Performance opportunities

None applies. Runs once per session start on small string lists.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::service::streaming` test module. No fixtures.

## Open questions

none.
