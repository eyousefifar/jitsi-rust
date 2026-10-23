---
id: lib-jitsi-meet:service/statistics/Events.ts
repo: lib-jitsi-meet
path: service/statistics/Events.ts
lang: ts
loc: 52
kind: source
priority: 2
target: client
subsystem: client.statistics
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/statistics/Events.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
---
## Purpose

String enum of the statistics-module event names: the internal stats event bus vocabulary.

## In the system

Consumed by `modules/statistics/statistics.ts`, `modules/statistics/RTPStatsCollector.js`, and `modules/connectivity/TrackStreamingStatus.ts` (CONNECTION_STATS listener). Pure data.

## Behavior notes

1. Pinned names include `AUDIO_LEVEL = 'statistics.audioLevel'`, `CONNECTION_STATS = 'statistics.connectionstats'`, `ENCODE_TIME_STATS = 'statistics.encode_time_stats'`, `INBOUND_VIDEO_STATS = 'statistics.inbound_video_stats'`, `BEFORE_DISPOSED = 'statistics.before_disposed'`, `BYTE_SENT_STATS = 'statistics.byte_sent_stats'` (lib-jitsi-meet:service/statistics/Events.ts:13-51).
2. `INBOUND_VIDEO_STATS` fires only while at least one remote stream receives bytes but decodes no frames, plus one empty-map event on recovery, as documented in the JSDoc (lib-jitsi-meet:service/statistics/Events.ts:40-51).

## Rust design

Behavior reference. `CONNECTION_STATS` is the feed of the freeze detector (see TrackStreamingStatus.spec record); its payload shape belongs in the Nitro stats schema (docs/05, C5).

## Performance opportunities

None applies. Constant data (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins the main members. No fixtures.

## Open questions

none.
