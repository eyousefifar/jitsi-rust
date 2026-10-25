---
id: lib-jitsi-meet:service/RTC/CodecMimeType.spec.ts
repo: lib-jitsi-meet
path: service/RTC/CodecMimeType.spec.ts
lang: ts
loc: 26
kind: test
priority: 2
target: client
subsystem: client.rtc
status: done
decision: port
risk: low
requirements: []
touchpoints: [SDP]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/CodecMimeType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/CodecMimeType.ts]]"
---
## Purpose

Regression guard for the public string constants of `CodecMimeType`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `service/RTC/CodecMimeType.ts` and pins each value against its exact string.

## Behavior notes

1. Pins `AV1 = 'av1'`, `H264 = 'h264'`, `OPUS = 'opus'`, `ULPFEC = 'ulpfec'`, `VP8 = 'vp8'`, `VP9 = 'vp9'` (lib-jitsi-meet:service/RTC/CodecMimeType.spec.ts:14-19).
2. The `RED` member exists in the enum but the spec does not pin it; the unknown-members test still closes the export set (lib-jitsi-meet:service/RTC/CodecMimeType.spec.ts:11-25).
1. Structure (citation-gate pass, grep-verified): see `keys` (CodecMimeType.spec.ts:23).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table; the Rust client workstream consumes it as a conformance check (docs/05, R-cl-001).

## Performance opportunities

None applies. Compile-time string equality checks, no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (SDP codec subtype strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings.

## Open questions

none.
