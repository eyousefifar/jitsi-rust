---
id: lib-jitsi-meet:service/RTC/VideoEncoderScalabilityMode.ts
repo: lib-jitsi-meet
path: service/RTC/VideoEncoderScalabilityMode.ts
lang: ts
loc: 39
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
tests_to_port: ["none (pinned via TPCUtils.spec.ts)"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
---
## Purpose

String enum of the WebRTC SVC scalability mode identifiers.

## In the system

Consumed by `modules/RTC/TPCUtils.ts` and `modules/RTC/TraceablePeerConnection.ts`. Pure data.

## Behavior notes

1. Five values: `L1T3`, `L2T3`, `L2T3_KEY`, `L3T3`, `L3T3_KEY` (lib-jitsi-meet:service/RTC/VideoEncoderScalabilityMode.ts:18-38).
2. The strings follow the W3C webrtc-svc notation and are sent to the encoder through `scalabilityMode`, so they are browser-API-visible but not network-visible.

## Rust design

Behavior reference. Port as a Rust enum in the client media configuration module alongside the encoding tables.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `none (pinned via TPCUtils.spec.ts)` pins the strings. No fixtures needed.

## Open questions

none.
