---
id: lib-jitsi-meet:modules/watchRTC/functions.ts
repo: lib-jitsi-meet
path: modules/watchRTC/functions.ts
lang: ts
loc: 35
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
  - "[[lib-jitsi-meet:modules/watchRTC/WatchRTC.ts]]"
---
## Purpose

Three pure predicates over init options: analytics enabled, rtcstats enabled, watchRTC enabled (lib-jitsi-meet:modules/watchRTC/functions.ts:7-35).

## In the system

Called by `Statistics.init`/`start` and `WatchRTC`.

## Behavior notes

1. `isAnalyticsEnabled` is false when `analytics.disabled` or `disableThirdPartyRequests` is set (lib-jitsi-meet:modules/watchRTC/functions.ts:7-11).
2. `isRtcstatsEnabled` and `isWatchRTCEnabled` default to false on missing keys (lib-jitsi-meet:modules/watchRTC/functions.ts:19-35).

## Rust design

No port. Trivial predicates; recorded as the config keys' semantics.

## Performance opportunities

None applies. Pure functions on a config object (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
