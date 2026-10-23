---
id: lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts
repo: lib-jitsi-meet
path: modules/videosipgw/VideoSIPGWConstants.ts
lang: ts
loc: 76
kind: source
priority: 2
target: client
subsystem: client.videosipgw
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
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts]]"
  - "[[lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

The video SIP gateway vocabulary: component availability statuses, session states, and error names (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts:6-61).

## In the system

Pure data. Exposed by `JitsiMeetJS` under `constants.sipVideoGW` (lib-jitsi-meet:JitsiMeetJS.ts:164) and re-exported for backward compatibility (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts:65-76).

## Behavior notes

1. Statuses: `available`, `busy`, `undefined`. Session states: `on`, `off`, `pending`, `retrying`, `failed`. Errors: `error_no_connection`, `error_session_already_exists` (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts:6-61).
2. `retrying` exists because jigasi retry logic surfaces as a distinct client state (lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts:40-46).

## Rust design

No port. Behavior reference for the `sip` crate (jigasi port): the rayo/jibri signaling jigasi produces must drive these client-visible states.

## Performance opportunities

None applies. Constant strings (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `VideoSIPGWConstants.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
