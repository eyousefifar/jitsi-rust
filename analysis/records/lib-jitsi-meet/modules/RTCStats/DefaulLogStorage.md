---
id: lib-jitsi-meet:modules/RTCStats/DefaulLogStorage.ts
repo: lib-jitsi-meet
path: modules/RTCStats/DefaulLogStorage.ts
lang: ts
loc: 40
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
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
---
## Purpose

`DefaultLogStorage` is the `LogCollector` sink that forwards buffered log lines to the rtcstats server as one `logs` stats entry (lib-jitsi-meet:modules/RTCStats/DefaulLogStorage.ts:4-6).

## In the system

Constructed only by `RTCStats.getDefaultLogCollector` (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:320-328). Note the file name misspells "Default" as "Defaul"; imports must match.

## Behavior notes

1. `isReady()` defers to `rtcStats.isTraceAvailable()`; the collector holds logs until the trace websocket exists (lib-jitsi-meet:modules/RTCStats/DefaulLogStorage.ts:25-27).
2. `storeLogs` sends the whole entry array as a single `RTCStatsEvents.LOG_EVENT` with null pcId (lib-jitsi-meet:modules/RTCStats/DefaulLogStorage.ts:37-39).

## Rust design

No port. Client behavior reference. The batch-per-flush shape (many log lines, one entry) is the pattern the Nitro stats module keeps in native.

## Performance opportunities

None applies. Log flush happens at event frequency with batching already built in (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream test. No new fixtures required.

## Open questions

none
