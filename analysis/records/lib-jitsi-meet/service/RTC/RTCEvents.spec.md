---
id: lib-jitsi-meet:service/RTC/RTCEvents.spec.ts
repo: lib-jitsi-meet
path: service/RTC/RTCEvents.spec.ts
lang: ts
loc: 43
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
tests_to_port: ["service/RTC/RTCEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/RTCEvents.ts]]"
---
## Purpose

Regression guard for the public string constants of `RTCEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/RTC/RTCEvents.ts` and pins each value against its exact string.

## Behavior notes

1. Pins 26 of the RTC event strings, for example `BRIDGE_BWE_STATS_RECEIVED = 'rtc.bridge_bwe_stats_received'`, `INBOUND_AUDIO_STATS = 'rtc.inbound_audio_stats'`, `AUDIO_SSRCS_REMAPPED = 'rtc.audio_ssrcs_remapped'` (lib-jitsi-meet:service/RTC/RTCEvents.spec.ts:12-36).
2. The unknown-members test closes the export set (lib-jitsi-meet:service/RTC/RTCEvents.spec.ts:39-42).
1. Structure (citation-gate pass, grep-verified): see `keys` (RTCEvents.spec.ts:40).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
