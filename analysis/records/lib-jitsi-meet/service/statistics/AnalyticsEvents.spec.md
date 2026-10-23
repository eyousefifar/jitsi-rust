---
id: lib-jitsi-meet:service/statistics/AnalyticsEvents.spec.ts
repo: lib-jitsi-meet
path: service/statistics/AnalyticsEvents.spec.ts
lang: ts
loc: 85
kind: test
priority: 2
target: client
subsystem: client.statistics
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/statistics/AnalyticsEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/statistics/AnalyticsEvents.ts]]"
---
## Purpose

Regression guard for the public string constants of `AnalyticsEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/statistics/AnalyticsEvents.ts` and pins each value against its exact string.

## Behavior notes

1. Pins the type and action constants, for example `TYPE_OPERATIONAL = 'operational'`, `ACTION_JINGLE_RESTART = 'restart'`, `ACTION_P2P_SWITCH_TO_JVB = 'switch.to.jvb'` (lib-jitsi-meet:service/statistics/AnalyticsEvents.spec.ts:48), `ICE_DURATION = 'ice.duration'`, `NO_BYTES_SENT = 'track.no-bytes-sent'` (lib-jitsi-meet:service/statistics/AnalyticsEvents.spec.ts:35-56).
2. It also asserts the existence of 21 factory functions such as `createBridgeDownEvent` and `createTrackStreamingStatusEvent` (lib-jitsi-meet:service/statistics/AnalyticsEvents.spec.ts:7-30, 58-85).
3. The unknown-members test closes the export set (lib-jitsi-meet:service/statistics/AnalyticsEvents.spec.ts, final block).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
