---
id: lib-jitsi-meet:modules/webaudio/AudioMixer.ts
repo: lib-jitsi-meet
path: modules/webaudio/AudioMixer.ts
lang: ts
loc: 98
kind: source
priority: 2
target: client
subsystem: client.audio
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
  - "[[lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
---
## Purpose

`AudioMixer` mixes several audio `MediaStream`s into one output stream through a WebAudio `MediaStreamAudioDestinationNode`; it is the wrapper `JitsiMeetJS.createAudioMixer` exposes (lib-jitsi-meet:modules/webaudio/AudioMixer.ts:7-11; lib-jitsi-meet:JitsiMeetJS.ts:175-177).

## In the system

Standalone utility used by noise-suppression and audio-effect pipelines in the app layer. Created per mixing session and disposed with `reset`.

## Behavior notes

1. `addMediaStream` accepts streams without audio tracks with only a warning; the check `!stream.getAudioTracks() || ...length === 0` still pushes the stream (lib-jitsi-meet:modules/webaudio/AudioMixer.ts:32-38).
2. `start` is idempotent: after the first call it returns the existing mixed stream (lib-jitsi-meet:modules/webaudio/AudioMixer.ts:47-51). With no streams added it warns and returns null (lib-jitsi-meet:modules/webaudio/AudioMixer.ts:55-59).
3. `reset` disconnects every source node and drops the AudioContext reference, but does not close the context; a new `start` creates a fresh one (lib-jitsi-meet:modules/webaudio/AudioMixer.ts:82-97).

## Rust design

No port. Client behavior reference. A native audio mixer for the Nitro path would replace the JS AudioContext graph; the reset-recreates-context lifecycle is the contract the fallback keeps.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native mixing via the capture pipeline (docs/10 C1 family) | Removes per-frame JS graph callbacks | Fallback must keep the same output stream semantics | docs/10-performance-playbook.md#3; mixing runs per audio frame |

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
