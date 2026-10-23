---
id: lib-jitsi-meet:modules/recording/recordingConstants.ts
repo: lib-jitsi-meet
path: modules/recording/recordingConstants.ts
lang: ts
loc: 41
kind: source
priority: 2
target: client
subsystem: client.recording
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/recording/RecordingManager.ts]]"
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

The recording vocabulary: `error` conditions, `mode` values, and `status` values exchanged with jibri through focus (lib-jitsi-meet:modules/recording/recordingConstants.ts:21-39).

## In the system

Pure data. Exposed by `JitsiMeetJS` under `constants.recording` (lib-jitsi-meet:JitsiMeetJS.ts:163) and consumed by `RecordingManager` and `JibriSession`.

## Behavior notes

1. Errors are XMPP-ish condition strings: `busy`, `error`, `policy-violation`, `resource-constraint`, `service-unavailable`, `unexpected-request` (lib-jitsi-meet:modules/recording/recordingConstants.ts:22-29). These match the `failure_reason` values the `jibri` IQ carries (docs/04).
2. Modes are `file` and `stream`; statuses are `off`, `on`, `pending`, all lowercase (lib-jitsi-meet:modules/recording/recordingConstants.ts:30-38). Note this differs from `JitsiTranscriptionStatus`, whose values are uppercase.

## Rust design

No port. Client behavior reference for the `recorder` (jibri port) and `focus` crates: the status attribute values in `jibri-recording-status` presence and the IQ `status`/`failure_reason` attributes must use exactly these strings.

## Performance opportunities

None applies. Constant strings (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `VideoSIPGWConstants.spec.ts`-style constant checks; recording constants are checked in `JibriSession.spec.ts` (other agent's batch). Fixture: a `jibri-recording-status` presence capture. Not required by this record alone.

## Open questions

none
