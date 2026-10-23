---
id: lib-jitsi-meet:modules/recording/JibriSession.ts
repo: lib-jitsi-meet
path: modules/recording/JibriSession.ts
lang: ts
loc: 366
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
  - "[[lib-jitsi-meet:modules/recording/recordingXMLUtils.ts]]"
  - "[[lib-jitsi-meet:modules/recording/recordingConstants.ts]]"
---
## Purpose

`JibriSession` is the client-side handle for one recording or live-stream session: identity, status, error, and the `jibri` IQ start/stop operations toward focus (lib-jitsi-meet:modules/recording/JibriSession.ts:45-63).

## In the system

Created by `RecordingManager` from presence updates and by the app to start recordings. Status updates arrive from two channels: jicofo presence and jibri (hidden-domain) presence.

## Behavior notes

1. `start()` sends `iq type='set'` with a `jibri` child, namespace `http://jitsi.org/protocol/jibri`, attributes `action='start'`, `recording_mode`, `streamid` (note: no underscore), `app_data`, and `you_tube_broadcast_id`; a result sets status `pending` and the session id parsed from the IQ (lib-jitsi-meet:modules/recording/JibriSession.ts:229-256, 355-370).
2. `stop()` is a static operation: same IQ shape with `action='stop'`; it needs the connection and focus MUC jid but not the session instance (lib-jitsi-meet:modules/recording/JibriSession.ts:264-292).
3. `getStatus` prefers the status set by the local UI flow and falls back to `_statusFromJicofo`, the value parsed from focus presence (lib-jitsi-meet:modules/recording/JibriSession.ts:75-85 per constructor paths at 63-72).
4. IQ errors map to the session `error` through `_setErrorFromIq` using the `recordingConstants.error` vocabulary (lib-jitsi-meet:modules/recording/JibriSession.ts:244-252).

## Rust design

No port. Behavior reference for the `recorder` and `focus` crates: the exact IQ attribute spellings above (`streamid`, `you_tube_broadcast_id`) are wire-critical; the `protocol` crate models this element and the conformance fixtures must match them.

## Performance opportunities

None applies. One IQ per user start/stop action (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `JibriSession.spec.ts` (other agent's batch). Fixture: one start-result IQ and one error IQ capture for protocol-crate tests. Not required by this record alone.

## Open questions

none
