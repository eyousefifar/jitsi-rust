---
id: lib-jitsi-meet:service/RTC/BridgeVideoType.ts
repo: lib-jitsi-meet
path: service/RTC/BridgeVideoType.ts
lang: ts
loc: 26
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: [colibri-json]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/BridgeVideoType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
---
## Purpose

String enum of the video types signaled to the bridge.

## In the system

Consumed by `JitsiConference.ts` and `modules/RTC/BridgeChannel.ts`. Pure data.

## Behavior notes

1. Four values: `camera`, `desktop`, `desktop_high_fps`, `none` (lib-jitsi-meet:service/RTC/BridgeVideoType.ts:10-25).
2. The values ride the bridge channel's receiver video constraints, so they are wire-visible to the colibri JSON dialect (docs/04 section 6).

## Rust design

Behavior reference. Port as a Rust enum with exact serde strings in the colibri-channel schema when the Nitro native decode lands (docs/05, C2).

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/BridgeVideoType.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
