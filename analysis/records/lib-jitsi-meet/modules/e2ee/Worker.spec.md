---
id: lib-jitsi-meet:modules/e2ee/Worker.spec.ts
repo: lib-jitsi-meet
path: modules/e2ee/Worker.spec.ts
lang: ts
loc: 150
kind: test
priority: 2
target: client
subsystem: client.e2ee
status: done
decision: port
risk: medium
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/e2ee/Worker.spec.ts"]
fixtures_needed: ["e2ee/"]
links:
  - "[[lib-jitsi-meet:modules/e2ee/Worker.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/Context.ts]]"
---
## Purpose

Tests the E2EE worker message protocol: enable/disable, initialize with a shared key, and the encode/decode stream plumbing.

## In the system

Karma unit test. The worker installs its handler on global scope; the test grabs it and posts messages with ReadableStream/WritableStream pairs (lib-jitsi-meet:modules/e2ee/Worker.spec.ts:5-21, 47-72).

## Behavior notes

1. With encryption enabled, a 12-byte video frame encrypts to 42 bytes: the 12-byte payload plus 16 byte GCM tag, 12 byte IV, and 2 bytes of trailer (lib-jitsi-meet:modules/e2ee/Worker.spec.ts:103-121).
2. With encryption disabled, frames pass through byte-identical (lib-jitsi-meet:modules/e2ee/Worker.spec.ts:124-128).
3. Enabling before `initialize`/`setKey` keeps encryption active once the shared key arrives (lib-jitsi-meet:modules/e2ee/Worker.spec.ts:130-148).

## Rust design

The worker is the seam a Nitro native E2EE module would replace. Port the message protocol (`setEnabled`, `initialize`, `setKey`, `encode`, `decode`) and the frame overhead contract into the Rust client core; the stream plumbing stays JS (R-cl-002 fallback).

## Performance opportunities

None applies to the test. In production this is a per-frame path: the Rust replacement must avoid one copy per frame (docs/10-performance-playbook.md#5; docs/05 C2 pattern).

## Tests and fixtures

Port the three cases plus the byte-length contract to the Rust E2EE module tests. Fixture: same encrypted-frame capture as Context.spec.

## Open questions

none.
