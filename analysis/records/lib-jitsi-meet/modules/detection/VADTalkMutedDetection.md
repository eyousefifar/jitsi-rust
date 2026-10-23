---
id: lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts
repo: lib-jitsi-meet
path: modules/detection/VADTalkMutedDetection.ts
lang: ts
loc: 164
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

`VADTalkMutedDetection` detects "talking while muted": when the mic is muted, a 700 ms window of VAD scores averaging above 0.6 fires `VAD_TALK_WHILE_MUTED` (lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts:10-28, 76-79).

## In the system

A detection service on `VADAudioAnalyser`. The mute state arrives through `changeMuteState` from the analyser's track-mute wiring.

## Behavior notes

1. While muted, individual scores above 0.9 (`VAD_VOICE_LEVEL`) start the processing window (lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts:17, 140-150).
2. If the window's average score exceeds 0.6 the detector emits once and resets; otherwise it re-arms the 700 ms window (lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts:76-87).
3. Unmuting resets the buffers and cancels the timer (lib-jitsi-meet:modules/detection/VADTalkMutedDetection.ts:106-109, 155-160).

## Rust design

No port. Client behavior reference. The constants (0.9 seed, 0.6 average, 700 ms) are the feature contract for a native implementation.

## Performance opportunities

None applies. Small fixed window over computed scores (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. Port the window rule as a Rust unit test. No new fixtures required.

## Open questions

none
