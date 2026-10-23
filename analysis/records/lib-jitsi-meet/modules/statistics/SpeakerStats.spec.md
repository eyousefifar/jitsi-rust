---
id: lib-jitsi-meet:modules/statistics/SpeakerStats.spec.ts
repo: lib-jitsi-meet
path: modules/statistics/SpeakerStats.spec.ts
lang: ts
loc: 60
kind: test
priority: 2
target: client
subsystem: client.statistics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/statistics/SpeakerStats.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStats.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts]]"
---
## Purpose

Tests the `SpeakerStats` per-participant dominant-speaker model.

## In the system

Karma unit test with the Jasmine clock mocked so dominant-speaker durations are deterministic (lib-jitsi-meet:modules/statistics/SpeakerStats.spec.ts:35-44).

## Behavior notes

1. `markAsHasLeft` flips `hasLeft()` to true and clears the dominant-speaker flag (lib-jitsi-meet:modules/statistics/SpeakerStats.spec.ts:12-23).
2. `setDisplayName` updates the stored name (lib-jitsi-meet:modules/statistics/SpeakerStats.spec.ts:25-32).
3. `getTotalDominantSpeakerTime` accumulates only wall time between `setDominantSpeaker(true)` and `setDominantSpeaker(false)`; three 100 ms spans total 300 ms (lib-jitsi-meet:modules/statistics/SpeakerStats.spec.ts:46-58).

## Rust design

Port as a struct `SpeakerStats { face_left, dominant, face_silence_timestamp, total_dominant_time }` with the same tick semantics against an injected clock. No allocation.

## Performance opportunities

None applies. O(1) per event, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Direct port to the client Rust core stats module. Vector: 3 dominant spans of 100 ms = 300 ms.

## Open questions

none.
