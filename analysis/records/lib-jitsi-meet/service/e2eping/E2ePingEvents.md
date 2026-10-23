---
id: lib-jitsi-meet:service/e2eping/E2ePingEvents.ts
repo: lib-jitsi-meet
path: service/e2eping/E2ePingEvents.ts
lang: ts
loc: 7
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
tests_to_port: ["service/e2eping/E2ePingEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/e2eping/e2eping.ts]]"
---
## Purpose

String enum of the end-to-end ping event name.

## In the system

Consumed by `JitsiMeetJS.ts` and `modules/e2eping/e2eping.ts`. Pure data.

## Behavior notes

1. One value: `E2E_RTT_CHANGED = 'e2eping.e2e_rtt_changed'` (lib-jitsi-meet:service/e2eping/E2ePingEvents.ts:6).

## Rust design

Behavior reference. The e2e RTT value is client-to-client telemetry; it rides the data channel, not the server (docs/06).

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/e2eping/E2ePingEvents.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
