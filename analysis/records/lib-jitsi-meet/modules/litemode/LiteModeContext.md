---
id: lib-jitsi-meet:modules/litemode/LiteModeContext.ts
repo: lib-jitsi-meet
path: modules/litemode/LiteModeContext.ts
lang: ts
loc: 69
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: low
requirements: [R-cl-002, R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/flags/FeatureFlags.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`LiteModeContext` installs a discard-all insertable stream on every remote receiver: media is received but never decoded, cutting decoder CPU for test scenarios (lib-jitsi-meet:modules/litemode/LiteModeContext.ts:15-18).

## In the system

Created by `JitsiConference` when the lite-mode flag is on. Hooks `REMOTE_TRACK_ADDED` and finds the matching `RTCRtpReceiver` on the active peer connection (lib-jitsi-meet:modules/litemode/LiteModeContext.ts:25-34, 46-52).

## Behavior notes

1. Guard symbol `kJitsiLiteMode` on the receiver object prevents installing the transform twice per receiver (lib-jitsi-meet:modules/litemode/LiteModeContext.ts:11, 54-57).
2. The transform drops frames by never calling `controller.enqueue`, while still piping readable to writable so the pipeline does not stall (lib-jitsi-meet:modules/litemode/LiteModeContext.ts:61-67).
3. A missing receiver only logs a warning; setup is skipped for that track (lib-jitsi-meet:modules/litemode/LiteModeContext.ts:48-52).

## Rust design

No port. Client behavior reference. This is exactly the C3-adjacent "decode skip" mode the Nitro media module needs for load testing: receive and authenticate frames, skip decode. The per-receiver install-once guard is the semantics to copy.

## Performance opportunities

None applies beyond its purpose: it exists to remove decoder cost. One-time setup per track (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. In the bridge load harness, lite-mode-style clients are the cheap fake endpoints. No new fixtures required.

## Open questions

none
