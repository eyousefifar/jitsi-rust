---
id: lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.spec.ts
repo: lib-jitsi-meet
path: modules/statistics/SpeakerStatsCollector.spec.ts
lang: ts
loc: 127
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
tests_to_port: ["modules/statistics/SpeakerStatsCollector.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStats.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
---
## Purpose

Tests that `SpeakerStatsCollector` keeps the per-user dominant-speaker ledger in sync with conference events.

## In the system

Karma unit test. It builds a mock conference around the real `EventEmitter`, instantiates the collector, and fires `USER_JOINED`, `DISPLAY_NAME_CHANGED`, `USER_LEFT`, and `DOMINANT_SPEAKER_CHANGED` (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.spec.ts:44-125).

## Behavior notes

1. The collector adds the local user to the stats map at construction (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.spec.ts:57-62).
2. `USER_JOINED` inserts a `SpeakerStats` entry with the display name; `DISPLAY_NAME_CHANGED` updates it; `USER_LEFT` keeps the entry and marks it left (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.spec.ts:64-102).
3. `DOMINANT_SPEAKER_CHANGED` sets the new speaker and clears all others, including the local user (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.spec.ts:104-126).

## Rust design

Port as an event-driven collector over the client event bus: a `HashMap<id, SpeakerStats>` updated by the four events. Single-owner, no locks in the JS shape.

## Performance opportunities

None applies. O(participants) per dominant-speaker change, no per-packet work (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four event sequences to the client Rust core stats module. No fixtures.

## Open questions

none.
