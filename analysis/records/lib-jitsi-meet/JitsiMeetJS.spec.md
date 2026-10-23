---
id: lib-jitsi-meet:JitsiMeetJS.spec.ts
repo: lib-jitsi-meet
path: JitsiMeetJS.spec.ts
lang: ts
loc: 39
kind: test
priority: 2
target: client
subsystem: client.media
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiMeetJS.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackErrors.ts]]"
  - "[[lib-jitsi-meet:service/RTC/MediaType.ts]]"
---
## Purpose

Tests `JitsiMeetJS.createLocalTracksFromMediaStreams` against a real canvas capture stream.

## In the system

Karma browser test. It builds a `canvas.captureStream(5)`, wraps it as a track descriptor with `sourceType: 'canvas'`, and calls the factory (lib-jitsi-meet:JitsiMeetJS.spec.ts:8-22).

## Behavior notes

1. A canvas stream with `mediaType: VIDEO` and `videoType: DESKTOP` produces exactly one local track (lib-jitsi-meet:JitsiMeetJS.spec.ts:18-21).
2. A descriptor whose `mediaType` is `AUDIO` but whose stream has video tracks throws `JitsiTrackErrors.TRACK_NO_STREAM_TRACKS_FOUND` (lib-jitsi-meet:JitsiMeetJS.spec.ts:24-37).

## Rust design

Browser-API bound. No Rust port. The media-type/stream consistency rule is a validation oracle for any Nitro media helper.

## Performance opportunities

None applies. One-shot factory calls, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Browser-only; keep in the JS test suite. The error contract ports as a client workstream unit test. No fixture needed beyond a canvas.

## Open questions

none.
