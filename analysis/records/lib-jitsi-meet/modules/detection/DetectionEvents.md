---
id: lib-jitsi-meet:modules/detection/DetectionEvents.ts
repo: lib-jitsi-meet
path: modules/detection/DetectionEvents.ts
lang: ts
loc: 63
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
  - "[[lib-jitsi-meet:modules/detection/NoAudioSignalDetection.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADNoiseDetection.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADReportingService.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`DetectionEvents` is the event-name enum of the VAD detection subsystem: seven events covering audio-input state, detector lifecycle, and VAD scores or reports (lib-jitsi-meet:modules/detection/DetectionEvents.ts:1-63).

## In the system

Pure data. Emitters are `NoAudioSignalDetection`, `VADNoiseDetection`, `VADReportingService`, `VADTalkMutedDetection`, and `TrackVADEmitter`. `JitsiMeetJS` re-exports under `events.detection` (lib-jitsi-meet:JitsiMeetJS.ts:347).

## Behavior notes

1. `VAD_SCORE_PUBLISHED` payloads carry timestamp, 0-1 score, the raw `Float32Array` PCM, and the device id; the PCM travels on the event (lib-jitsi-meet:modules/detection/DetectionEvents.ts:44-54).
2. `VAD_REPORT_PUBLISHED` payloads are per-device aggregates: timestamp, average VAD score, device id (lib-jitsi-meet:modules/detection/DetectionEvents.ts:34-42).
3. `AUDIO_INPUT_STATE_CHANGE` and `NO_AUDIO_INPUT` are local hardware-health signals from the no-audio-signal detector; `DETECTOR_STATE_CHANGE` signals any detector becoming active or inactive (lib-jitsi-meet:modules/detection/DetectionEvents.ts:3-24).

## Rust design

No port. Client behavior reference. In the Nitro audio module the score publication would move native-side; the payload shape with attached PCM is what the JS fallback must keep (R-cl-002).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep VAD scores and PCM in native, publish typed events without copying Float32Array across JSI (docs/10 C1/C5) | Removes per-4096-sample JS allocation | Fallback JS path must keep the same event shape | docs/10-performance-playbook.md#3; PCM events fire at audio-frame rate |

## Tests and fixtures

Upstream reference test: `DetectionEvents.spec.ts` checks constants (other agent's batch). No new fixtures required.

## Open questions

none
