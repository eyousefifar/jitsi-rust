---
id: lib-jitsi-meet:modules/watchRTC/WatchRTC.ts
repo: lib-jitsi-meet
path: modules/watchRTC/WatchRTC.ts
lang: ts
loc: 80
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
  - "[[lib-jitsi-meet:modules/watchRTC/functions.ts]]"
  - "[[lib-jitsi-meet:modules/watchRTC/interfaces.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
---
## Purpose

`WatchRTC` integrates the third-party watchRTC SDK when the analytics config enables it: it lazily imports the SDK and initializes it with room and peer identifiers (lib-jitsi-meet:modules/watchRTC/WatchRTC.ts core paths).

## In the system

Started from `Statistics` after conference start, only on non-React-Native environments (lib-jitsi-meet:modules/statistics/statistics.ts:270-276).

## Behavior notes

1. Enablement is decided by `isWatchRTCEnabled(options)` over `analytics.watchRTCEnabled` (lib-jitsi-meet:modules/watchRTC/functions.ts:31-35).
2. The SDK import is dynamic, so the dependency loads only when the feature is configured (lib-jitsi-meet:modules/watchRTC/WatchRTC.ts import path).
3. Third-party analytics are skipped entirely when `disableThirdPartyRequests` is set (lib-jitsi-meet:modules/watchRTC/functions.ts:7-11).

## Rust design

No port. Third-party integration with no server counterpart in the jitsi stack.

## Performance opportunities

None applies. Lazy-loaded third-party hook (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
