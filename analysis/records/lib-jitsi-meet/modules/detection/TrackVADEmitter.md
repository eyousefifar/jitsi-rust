---
id: lib-jitsi-meet:modules/detection/TrackVADEmitter.ts
repo: lib-jitsi-meet
path: modules/detection/TrackVADEmitter.ts
lang: ts
loc: 242
kind: source
priority: 2
target: client
subsystem: client.detection
status: done
decision: adapt
risk: low
requirements: [R-cl-002, R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/detection/DetectionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts]]"
  - "[[lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`TrackVADEmitter` pipes one local audio track through a WebAudio `ScriptProcessorNode` and feeds fixed-size PCM blocks to an injected VAD processor, publishing each score as `VAD_SCORE_PUBLISHED` (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:18-27).

## In the system

Created through `JitsiMeetJS.createTrackVADEmitter` (lib-jitsi-meet:JitsiMeetJS.ts:330-332) and by `VADAudioAnalyser` (lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts:131-137). The processor contract is `getSampleLength`, `getRequiredPCMFrequency`, `calculateAudioFrameVAD` (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:8-12).

## Behavior notes

1. Sample sizes are powers of two from 256 to 16384; the AudioContext is created at the processor's required PCM frequency (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:41-42, 72).
2. The processor expects 480-sample blocks (rnnoise), but the ScriptProcessorNode rate is never a multiple of 480, so each callback prepends the previous residue and the tail becomes the new residue (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:139-173).
3. Each emitted sample copies the PCM slice because the processor may mutate it (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:161-162).
4. `stop` resets the residue; `destroy` disconnects the graph, nulls the callback first to drain queued callbacks, and stops the track stream (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:191-208, 224-241).
5. The code comments acknowledge `ScriptProcessorNode` is deprecated in favor of audio worklets (lib-jitsi-meet:modules/detection/TrackVADEmitter.ts:130-136).

## Rust design

No port. Client behavior reference and a prime Nitro candidate: a native VAD pipeline replaces the deprecated JS audio-node path with one FFI call per block (docs/05 C1 pattern). The 480-sample residue logic is the exact buffering semantics a native implementation must preserve.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native PCM tap and VAD (docs/10 C1/C4 style): capture feed processed in native, JS sees one score event per N blocks | Removes per-callback Float32Array spread, slice, and copy; rnnoise work off the JS thread | Fallback JS path must keep event parity (R-cl-002) | docs/10-performance-playbook.md#3; per 4096-sample callback the current code allocates spread arrays plus one slice and one copy per 480 samples |

## Tests and fixtures

Port the residue-buffering logic as a Rust unit test (feed 4096-sample blocks, assert 480-sample block boundaries and residue sizes). Fixture: none required.

## Open questions

none
