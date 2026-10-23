---
id: lib-jitsi-meet:modules/statistics/statistics.ts
repo: lib-jitsi-meet
path: modules/statistics/statistics.ts
lang: ts
loc: 477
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
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts]]"
  - "[[lib-jitsi-meet:modules/watchRTC/WatchRTC.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

`Statistics` is the static hub for all client statistics: init options, analytics forwarding, local audio-level collection, per-peerconnection RTP stats, and periodic average reporting (lib-jitsi-meet:modules/statistics/statistics.ts:34-36).

## In the system

Initialized by `JitsiMeetJS.init` (lib-jitsi-meet:JitsiMeetJS.ts:387) and per-conference by `JitsiConference` (`startRTPStats`, `startLocalStats`).

## Behavior notes

1. `init` sets `audioLevelsEnabled` from `disableAudioLevels`, honors `pcStatsInterval` and `audioLevelsInterval` overrides, and starts `LocalStats` and `WatchRTC` (lib-jitsi-meet:modules/statistics/statistics.ts:114-133).
2. `startLocalStats(track, callback)` registers a per-audio-track callback fired on every level update; it is the path `createLocalTracks` uses (lib-jitsi-meet:modules/statistics/statistics.ts:138-140).
3. `sendAnalyticsAndLog` vs `sendAnalytics` differ only in whether the event also lands in the log transport; both forward to `AnalyticsAdapter` (lib-jitsi-meet:modules/statistics/statistics.ts:209-243).
4. Remote stats run one `RTPStats` collector per peer connection with the configured intervals, emitting `CONNECTION_STATS` and `INBOUND_VIDEO_STATS` (lib-jitsi-meet:modules/statistics/statistics.ts:278-300; lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:454-472).
5. Disposal emits `BEFORE_DISPOSED` so listeners flush before teardown (lib-jitsi-meet:modules/statistics/statistics.ts:423).

## Rust design

No port. Behavior reference. The Nitro `stats` module replaces the JS hub with typed snapshots (docs/10 C5); the interval semantics (`pcStatsInterval` default, audio-level interval) define the native poll budget.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| C5: native stats ring buffers, one snapshot() typed struct | Kills per-packet JS loops | Units must match bridge stats | docs/10-performance-playbook.md#3 |

## Tests and fixtures

Upstream reference tests live in the collector specs. No new fixtures required by this file alone.

## Open questions

1. The default `pcStatsInterval` value. Grep the constructor assignments; resolve in a second pass.
