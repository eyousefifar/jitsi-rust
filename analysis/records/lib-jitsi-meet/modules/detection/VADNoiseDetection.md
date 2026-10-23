---
id: lib-jitsi-meet:modules/detection/VADNoiseDetection.ts
repo: lib-jitsi-meet
path: modules/detection/VADNoiseDetection.ts
lang: ts
loc: 223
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
---
## Purpose

`VADNoiseDetection` flags a noisy microphone: over a 1500 ms window the average VAD score stays low while the average PCM audio level stays high, which means audible noise the VAD does not classify as voice (lib-jitsi-meet:modules/detection/VADNoiseDetection.ts:11-35).

## In the system

A detection service on `VADAudioAnalyser`; consumes `VAD_SCORE_PUBLISHED` payloads and emits `VAD_NOISY_DEVICE` and `DETECTOR_STATE_CHANGE`.

## Behavior notes

1. Decision rule per window: `scoreAvg < 0.2 && audioLevelAvg > 0.04` over the accumulated arrays (lib-jitsi-meet:modules/detection/VADNoiseDetection.ts:111-115).
2. Per-sample gates seed the buffers: only samples with VAD score above 0.2 or audio level above 0.02 enter the averages (lib-jitsi-meet:modules/detection/VADNoiseDetection.ts:23-29, 184-197).
3. The window closes 1500 ms after the first qualifying sample; results are evaluated once, then the context resets (lib-jitsi-meet:modules/detection/VADNoiseDetection.ts:35, 204, 120-121).
4. Muting or deactivation resets the buffers and cancels the timer (lib-jitsi-meet:modules/detection/VADNoiseDetection.ts:151-154).

## Rust design

No port. Client behavior reference. The constants above are the noise-detector contract a native port of this feature must match for identical UX.

## Performance opportunities

None applies. Averages over at most a 1500 ms window of already-computed scores (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. Port the window rule as a Rust unit test with synthetic score arrays. No new fixtures required.

## Open questions

none
