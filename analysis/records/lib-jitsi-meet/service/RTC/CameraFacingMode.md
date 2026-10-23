---
id: lib-jitsi-meet:service/RTC/CameraFacingMode.ts
repo: lib-jitsi-meet
path: service/RTC/CameraFacingMode.ts
lang: ts
loc: 21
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
tests_to_port: ["service/RTC/CameraFacingMode.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
---
## Purpose

String enum of the getUserMedia facingMode constraint values.

## In the system

Consumed by `modules/RTC/RTCUtils.js` and `modules/RTC/JitsiLocalTrack.ts`. Pure data.

## Behavior notes

1. Two values: `environment` and `user`; the W3C `left`/`right` values are deliberately absent (lib-jitsi-meet:service/RTC/CameraFacingMode.ts:10-21).

## Rust design

Behavior reference. Browser constraint vocabulary, no Rust role.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/CameraFacingMode.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
