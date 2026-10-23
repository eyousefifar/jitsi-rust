---
id: lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts
repo: lib-jitsi-meet
path: modules/detection/NoAudioSignalDetection.ts
lang: ts
loc: 157
kind: source
priority: 2
target: client
subsystem: client.detection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts]]"
  - "[[lib-jitsi-meet:modules/detection/DetectionEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackEvents.ts]]"
---
## Purpose

`NoAudioSignalDetection` watches the local audio track's levels and fires `NO_AUDIO_INPUT` when the device produces constant zero signal, meaning broken or hardware-muted hardware (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:19-24).

## In the system

Registered on `VADAudioAnalyser` as a detection service or driven by track audio-level events; subscribes to `TRACK_ADDED` on the conference (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:44).

## Behavior notes

1. Silence must persist 4000 ms before the event fires; any non-zero level cancels the pending timer (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:14, 82-96).
2. The event fires at most once per detector lifetime (`_eventFired` latch), so UI prompts are not repeated (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:83-85, 89).
3. `AUDIO_INPUT_STATE_CHANGE` fires on every boolean flip of `audioLevel !== 0`, including the first observation (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:63-74).
4. Only local streams are processed (lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts:107-110).

## Rust design

No port. Client behavior reference. The latch plus debounce pattern is what a native device-health monitor keeps; zero-level semantics differ from `ActiveDeviceDetector`'s 0.008 threshold (that one reads `LocalStatsCollector` levels, this one raw track levels).

## Performance opportunities

None applies. One comparison per audio-level event plus one timer (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. Port the debounce/latch logic as a Rust unit test in the native device module. No new fixtures required.

## Open questions

none
