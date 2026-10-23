---
id: lib-jitsi-meet:service/connectivity/ConnectionQualityEvents.ts
repo: lib-jitsi-meet
path: service/connectivity/ConnectionQualityEvents.ts
lang: ts
loc: 13
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/connectivity/ConnectionQualityEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
---
## Purpose

String enum of the connection-quality event names.

## In the system

Consumed by `JitsiMeetJS.ts`, `modules/connectivity/ConnectionQuality.ts`, and `modules/statistics/AvgRTPStatsReporter.ts`. Pure data.

## Behavior notes

1. Two values: `LOCAL_STATS_UPDATED = 'cq.local_stats_updated'` and `REMOTE_STATS_UPDATED = 'cq.remote_stats_updated'` (lib-jitsi-meet:service/connectivity/ConnectionQualityEvents.ts:6, 12).
2. Both carry connection statistics payloads documented in the JSDoc (lib-jitsi-meet:service/connectivity/ConnectionQualityEvents.ts:3-12).

## Rust design

Behavior reference. The stats payload shape feeds the Nitro stats module schema (docs/05, C5).

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/connectivity/ConnectionQualityEvents.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
