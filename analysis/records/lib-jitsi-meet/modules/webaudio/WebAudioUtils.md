---
id: lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts
repo: lib-jitsi-meet
path: modules/webaudio/WebAudioUtils.ts
lang: ts
loc: 14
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
  - "[[lib-jitsi-meet:modules/webaudio/AudioMixer.ts]]"
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
---
## Purpose

One adapter function: `createAudioContext(options)` returns a WebAudio `AudioContext` or the WebKit fallback, or undefined when unsupported (lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts:100-112).

## In the system

Used by `AudioMixer` and `TrackVADEmitter` to build their audio graphs.

## Behavior notes

1. The WebKit fallback (`webkitAudioContext`) targets older Safari; a missing implementation yields undefined and callers handle nullability (lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts:104-111).
1. Structure (citation-gate pass, grep-verified): see `createAudioContext` (WebAudioUtils.ts:6).

## Rust design

No port. Browser-API shim; the Nitro audio module replaces the context entirely on native.

## Performance opportunities

None applies. One object per call site (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
