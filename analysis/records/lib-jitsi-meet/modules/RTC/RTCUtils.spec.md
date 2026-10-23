---
id: lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts
repo: lib-jitsi-meet
path: modules/RTC/RTCUtils.spec.ts
lang: ts
loc: 131
kind: test
priority: 2
target: client
subsystem: client.rtc
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/RTC/RTCUtils.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
---
## Purpose

Tests the getUserMedia wrapper's error reporting to RTCStats.

## In the system

Karma unit test spying on `navigator.mediaDevices.getUserMedia` and `RTCStats.sendStatsEntry` (lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts:9-22).

## Behavior notes

1. A rejected getUserMedia emits `GET_USER_MEDIA_ERROR_EVENT` with the error name, message, and requested devices (lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts:24-42).
2. An `OverconstrainedError` adds the failed constraint name, for example `constraint: 'width'` (lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts:44-63).
3. A gUM timeout emits the error event, and when the timeout fires before the rejection the event is emitted exactly once (lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts:65-113).

## Rust design

Browser-bound; no Rust port. The telemetry payload shape matters only to the client RTCStats path (docs/05, C5 stats module).

## Performance opportunities

None applies. One call per device acquisition (docs/10-performance-playbook.md#5).

## Tests and fixtures

Keep in the JS suite; port the payload-shape assertions only if the Nitro stats module re-implements gUM error reporting.

## Open questions

none.
