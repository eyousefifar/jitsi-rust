---
id: lib-jitsi-meet:modules/RTCStats/interfaces.ts
repo: lib-jitsi-meet
path: modules/RTCStats/interfaces.ts
lang: ts
loc: 5
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
---
## Purpose

One interface: `ITraceOptions { endpoint, isBreakoutRoom, meetingFqn }`, the trace-connection options for the rtcstats websocket (lib-jitsi-meet:modules/RTCStats/interfaces.ts:1-5).

## In the system

Used by `RTCStats.startWithConnection` and `_connectTrace` (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:89-96, 232-244).

## Behavior notes

1. `isBreakoutRoom` is a trace-level flag: breakout rooms get their own trace connection context (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:168-189).

## Rust design

No port. Type-only file; kept as the shape of trace options for the Nitro stats module.

## Performance opportunities

None applies. Type declarations only (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No new fixtures required.

## Open questions

none
