---
id: lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.spec.ts
repo: lib-jitsi-meet
path: modules/videosipgw/VideoSIPGWConstants.spec.ts
lang: ts
loc: 55
kind: test
priority: 2
target: client
subsystem: client.videosipgw
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/videosipgw/VideoSIPGWConstants.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts]]"
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts]]"
---
## Purpose

Regression guard for the public string constants of `VideoSIPGWStatusConstants/VideoSIPGWStateConstants/VideoSIPGWErrorConstants`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `modules/videosipgw/VideoSIPGWConstants.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 3 status strings (`available`, `undefined`, `busy`), 5 state strings (`on`, `off`, `pending`, `retrying`, `failed`), and 2 error strings (`error_no_connection`, `error_session_already_exists`) (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.spec.ts:24-48).
2. The unknown-members test closes the export set (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.spec.ts:51-54).
1. Structure (citation-gate pass, grep-verified): see `keys` (VideoSIPGWConstants.spec.ts:52).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (SIP gateway state vocabulary)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
