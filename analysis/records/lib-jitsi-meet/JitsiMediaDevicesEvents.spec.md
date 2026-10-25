---
id: lib-jitsi-meet:JitsiMediaDevicesEvents.spec.ts
repo: lib-jitsi-meet
path: JitsiMediaDevicesEvents.spec.ts
lang: ts
loc: 23
kind: test
priority: 2
target: client
subsystem: client.media
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiMediaDevicesEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMediaDevicesEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiMediaDevicesEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiMediaDevicesEvents.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 3 device event strings: `DEVICE_LIST_CHANGED = 'mediaDevices.devicechange'`, `PERMISSIONS_CHANGED = 'rtc.permissions_changed'`, `PERMISSION_PROMPT_IS_SHOWN = 'mediaDevices.permissionPromptIsShown'` (lib-jitsi-meet:JitsiMediaDevicesEvents.spec.ts:14-16).
2. The unknown-members test closes the export set (lib-jitsi-meet:JitsiMediaDevicesEvents.spec.ts:19-22).
1. Structure (citation-gate pass, grep-verified): see `keys` (JitsiMediaDevicesEvents.spec.ts:20).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
