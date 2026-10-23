---
id: lib-jitsi-meet:JitsiTranscriptionStatus.ts
repo: lib-jitsi-meet
path: JitsiTranscriptionStatus.ts
lang: ts
loc: 16
kind: source
priority: 2
target: client
subsystem: client.conference
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["componentversions", "json-message@http://jitsi.org/jitmeet"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiTranscriptionStatus` is a two-value enum, `OFF` and `ON`, describing transcription state (lib-jitsi-meet:JitsiTranscriptionStatus.ts:1-12).

## In the system

Pure data. `JitsiMeetJS` exposes it under `constants.transcriptionStatus` (lib-jitsi-meet:JitsiMeetJS.ts:166). The transcription feature is driven by jigasi on the server side; see the jigasi records.

## Behavior notes

1. Only two values exist, and they are uppercase string literals `'OFF'` and `'ON'`, not booleans (lib-jitsi-meet:JitsiTranscriptionStatus.ts:6, 11).
2. Lines 14-16 re-export `ON` and `OFF` for backward compatibility with JavaScript callers. The values are identical.

## Rust design

No port. Client behavior reference. Any transcriber-status signaling the `sip` crate produces must round-trip through these uppercase strings when a stock client displays it.

## Performance opportunities

None applies. The file holds two constant strings; there is no data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiTranscriptionStatus.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiTranscriptionStatus.spec.ts). No new fixtures required by this file.

## Open questions

none
