---
id: lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts
repo: lib-jitsi-meet
path: modules/statistics/AnalyticsAdapter.ts
lang: ts
loc: 385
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
  - "[[lib-jitsi-meet:service/statistics/AnalyticsEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`AnalyticsAdapter` fans analytics events out to registered handlers (`IAnalyticsHandler` implementations such as Amplitude, CallStats, rtcstats) and caches events sent before any handler is attached (lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts:39-49, 151-160).

## In the system

Exposed as `JitsiMeetJS.analytics` (lib-jitsi-meet:JitsiMeetJS.ts:156); disposed by `init` when analytics are disabled (lib-jitsi-meet:JitsiMeetJS.ts:395-398).

## Behavior notes

1. `_sendEvent` iterates handlers and catches per-handler failures so one broken handler cannot break analytics (lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts:151-160).
2. `dispose` calls each handler's optional `dispose` and flips a `disposed` flag; later sends become no-ops (lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts:275-287).
3. Event objects carry the `IAnalyticsEvent` shape with name and properties from `AnalyticsEvents` builders (lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts:13-36).

## Rust design

No port. Client-side analytics plumbing with no server counterpart in the jitsi stack.

## Performance opportunities

None applies. Analytics at event frequency with no data-path role (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream unit test. No new fixtures required.

## Open questions

none
