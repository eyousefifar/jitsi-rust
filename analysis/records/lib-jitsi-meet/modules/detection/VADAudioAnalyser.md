---
id: lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts
repo: lib-jitsi-meet
path: modules/detection/VADAudioAnalyser.ts
lang: ts
loc: 253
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
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
  - "[[lib-jitsi-meet:modules/detection/DetectionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADNoiseDetection.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

`VADAudioAnalyser` multiplexes one `TrackVADEmitter` across the conference's local audio track and fans each VAD score out to registered detection services (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:40-44).

## In the system

Created by `JitsiConference`; detection services implement the `IVADDetectionService` interface: `changeMuteState`, `isActive`, `processVADScore`, `reset`, plus event subscription (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:25-31).

## Behavior notes

1. Emitter sample rate is fixed at 4096 samples per callback (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:17).
2. The emitter runs only while at least one detector is active; `DETECTOR_STATE_CHANGE` from any service recomputes the active set, and the comment states the emitter "uses a considerable amount of CPU" (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:109-125).
3. Track lifecycle drives wiring: local track added starts the pipeline, removed stops it, mute changes forward to every service's `changeMuteState` (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:99-101).
4. Init is serialized through a promise chain so overlapping track-added events cannot race emitter creation (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:92, 131-160).

## Rust design

No port. Client behavior reference. The active-detector gating is the resource policy a native VAD module keeps: zero cost when no detector wants scores.

## Performance opportunities

None applies beyond the emitter itself (recorded on `TrackVADEmitter`). The multiplexer adds one array iteration per score (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
