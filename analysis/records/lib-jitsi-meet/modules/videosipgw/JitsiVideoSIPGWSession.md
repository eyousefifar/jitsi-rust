---
id: lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts
repo: lib-jitsi-meet
path: modules/videosipgw/JitsiVideoSIPGWSession.ts
lang: ts
loc: 167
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
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts]]"
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
---
## Purpose

`JitsiVideoSIPGWSession` is one SIP call session's client-side state machine: `undefined` initially, moving through `pending`/`on`/`retrying`/`failed`/`off`, driven by `jibri` IQ start/stop toward the room (lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts:19-46).

## In the system

Created by `VideoSIPGW.createVideoSIPGWSession`; state changes surface as a local `STATE_CHANGED` and the manager re-emits them on the room emitter.

## Behavior notes

1. `start` and `stop` send the same `jibri` IQ family as recording (action `start`/`stop`) but toward the SIP address context; error replies set `STATE_FAILED` (lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts:58-101).
2. Guards: starting an already on/off/pending/retrying session warns and no-ops; stopping an off or failed session warns and no-ops (lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts:93-121).
3. The initial state is deliberately not `STATE_OFF`; `off` is only reachable after a session that was on was stopped (lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts:45-46).

## Rust design

No port. Behavior reference for the `sip` crate: the state vocabulary and the IQ re-use confirm that jigasi rides the jibri IQ plumbing; the `focus` crate routes both.

## Performance opportunities

None applies. One IQ per user action (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

none
