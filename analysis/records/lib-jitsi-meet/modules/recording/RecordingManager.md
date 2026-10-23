---
id: lib-jitsi-meet:modules/recording/RecordingManager.ts
repo: lib-jitsi-meet
path: modules/recording/RecordingManager.ts
lang: ts
loc: 326
kind: source
priority: 2
target: client
subsystem: client.recording
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/protocol/jibri", "jibri-recording-status presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
  - "[[lib-jitsi-meet:modules/recording/recordingXMLUtils.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

`RecordingManager` owns the set of active `JibriSession` objects for a room: it starts sessions, folds presence updates into them, and emits `JibriSessionEvents` state changes (lib-jitsi-meet:modules/recording/RecordingManager.ts:19-22).

## In the system

Created by `JitsiConference` with the room's `ChatRoom`; `ChatRoom` routes presence and member-left events into `onPresence` and `onMemberLeft`.

## Behavior notes

1. Presence routing: focus presence carries `jibri-recording-status`; hidden-domain presence carries the jibri view; other senders are ignored (lib-jitsi-meet:modules/recording/RecordingManager.ts:91-97).
2. Member left: the session bound to that jibri jid gets an empty status and a cleared jid, which the UI reads as "stopped unexpectedly" (lib-jitsi-meet:modules/recording/RecordingManager.ts:99-113).
3. A race is handled explicitly: a `pending` presence update can create the session before the IQ result returns, so `startRecording` only adds and emits when the session id is not already present (lib-jitsi-meet:modules/recording/RecordingManager.ts:124-140).
4. Session updates emit on the room's event emitter with the session and the initiator jid (lib-jitsi-meet:modules/recording/RecordingManager.ts:220-228).

## Rust design

No port. Behavior reference for the `focus` crate: focus must emit `jibri-recording-status` presence exactly as parsed here, and jibri (the `recorder` crate) must join the MUC from the hidden domain with the presence shape `recordingXMLUtils` expects.

## Performance opportunities

None applies. Presence-event-rate bookkeeping (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `JibriSession.spec.ts` covers manager flows (other agent's batch). Fixture: a focus presence plus a jibri hidden-domain presence pair. Not required by this record alone.

## Open questions

none
