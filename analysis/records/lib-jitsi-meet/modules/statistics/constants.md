---
id: lib-jitsi-meet:modules/statistics/constants.ts
repo: lib-jitsi-meet
path: modules/statistics/constants.ts
lang: ts
loc: 6
kind: source
priority: 2
target: client
subsystem: client.stats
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
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
---
## Purpose

One constant: `SPEAKERS_AUDIO_LEVELS = 5`, the number of remote audio receivers whose levels are read through `RTCRtpReceiver.getSynchronizationSources` (lib-jitsi-meet:modules/statistics/constants.ts:1-6).

## In the system

The comment states the API is slow with many receivers, so the client caps the sampling to five speakers to save CPU.

## Behavior notes

1. The cap is a deliberate client CPU guard on a known-slow WebRTC API (lib-jitsi-meet:modules/statistics/constants.ts:1-6).

## Rust design

No port. Behavior reference for the Nitro stats module: the native path can raise this cap because `getSynchronizationSources` cost does not apply, but the JS fallback must keep it.

## Performance opportunities

None applies beyond documenting the existing cap (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
