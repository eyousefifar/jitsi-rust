---
id: lib-jitsi-meet:service/RTC/Resolutions.spec.ts
repo: lib-jitsi-meet
path: service/RTC/Resolutions.spec.ts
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
tests_to_port: ["service/RTC/Resolutions.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/Resolutions.ts]]"
---
## Purpose

Regression guard for the public string constants of `Resolutions`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/RTC/Resolutions.ts` and pins each value against its exact string.

## Behavior notes

1. Pins all 13 resolution entries, for example `R2160 = { width: 3840, height: 2160 }`, `qhd = { width: 960, height: 540 }`, `vga = { width: 640, height: 480 }`, `R180 = { width: 320, height: 180 }` (lib-jitsi-meet:service/RTC/Resolutions.spec.ts:24-36).
2. The unknown-members test closes the key set (lib-jitsi-meet:service/RTC/Resolutions.spec.ts:39-42).
1. Structure (citation-gate pass, grep-verified): see `keys` (Resolutions.spec.ts:40).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
