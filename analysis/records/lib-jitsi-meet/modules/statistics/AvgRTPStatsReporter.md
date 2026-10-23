---
id: lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts
repo: lib-jitsi-meet
path: modules/statistics/AvgRTPStatsReporter.ts
lang: ts
loc: 1061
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
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

`AvgRTPStatsReporter` averages RTP statistics over an interval and periodically sends batched analytics events: local RTT, per-remote RTT, JVB end-to-end RTT, bandwidth, packet loss, bitrate, resolutions, and framerates (lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts:355-360, 183-260).

## In the system

Created per conference; consumes `CONNECTION_STATS` events and the conference's participant list.

## Behavior notes

1. `AverageStatReport` is the accumulator: it holds sums and counts and computes averages only over valid entries (lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts:29-99).
2. `ConnectionAvgStats` batches several accumulators and emits one analytics event per cycle, including `jvbEnd2EndRTT` derived from remote and local RTTs (lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts:101-300, 243-253).
3. Invalid data is skipped per field: for example `jvbRTT` must be a number before entering the average (lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts:301).
4. Reporting content adapts to P2P mode and participant count (lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts:630-651).

## Rust design

No port. Client behavior reference. The averaged analytics names are outside the wire protocol; the interesting fact for the `bridge` crate is only that clients sample and average rather than stream raw values, so bridge-side stats storage can be coarse.

## Performance opportunities

None applies. Batching is already the design; the loop runs once per reporting interval (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

1. The default reporting interval constant. Resolve by reading the constructor defaults in a second pass.
