---
id: lib-jitsi-meet:service/RTC/BridgeVideoType.spec.ts
repo: lib-jitsi-meet
path: service/RTC/BridgeVideoType.spec.ts
lang: ts
loc: 24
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
tests_to_port: ["service/RTC/BridgeVideoType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/BridgeVideoType.ts]]"
---
## Purpose

Regression guard for the public string constants of `BridgeVideoType`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/RTC/BridgeVideoType.ts` and pins each value against its exact string.

## Behavior notes

1. Pins `CAMERA = 'camera'`, `DESKTOP = 'desktop'`, `DESKTOP_HIGH_FPS = 'desktop_high_fps'`, `NONE = 'none'` (lib-jitsi-meet:service/RTC/BridgeVideoType.spec.ts:14-17).
2. The unknown-members test closes the export set (lib-jitsi-meet:service/RTC/BridgeVideoType.spec.ts:20-23).
1. Structure (citation-gate pass, grep-verified): see `keys` (BridgeVideoType.spec.ts:21).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (colibri channel video-type strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
