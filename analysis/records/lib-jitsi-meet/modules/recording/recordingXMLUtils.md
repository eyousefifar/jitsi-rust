---
id: lib-jitsi-meet:modules/recording/recordingXMLUtils.ts
repo: lib-jitsi-meet
path: modules/recording/recordingXMLUtils.ts
lang: ts
loc: 70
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
---
## Purpose

Three parsers for recording signaling: focus presence updates, hidden-domain (jibri) presence updates, and the session id from a jibri IQ result (lib-jitsi-meet:modules/recording/recordingXMLUtils.ts:42-111).

## In the system

Used by `RecordingManager.onPresence` and `JibriSession` start/stop flows.

## Behavior notes

1. `getFocusRecordingUpdate` reads the `jibri-recording-status` child element and its attributes `failure_reason`, `initiator`, `recording_mode`, `session_id`, `status`; missing element returns undefined (lib-jitsi-meet:modules/recording/recordingXMLUtils.ts:68-82).
2. `getHiddenDomainUpdate` reads child elements `live-stream-view-url`, `mode` (lowercased), and `session_id` from the jibri participant's presence (lib-jitsi-meet:modules/recording/recordingXMLUtils.ts:91-101).
3. `getSessionIdFromIq` reads the `session_id` attribute of the `jibri` element in an IQ result (lib-jitsi-meet:modules/recording/recordingXMLUtils.ts:109-111).

## Rust design

No port. Behavior reference for the `recorder` and `focus` crates: these are the exact presence/IQ shapes a stock client parses, so the server side must emit them verbatim. The `protocol` crate models these elements.

## Performance opportunities

None applies. DOM parsing at presence-event frequency (docs/10-performance-playbook.md#5).

## Tests and fixtures

Fixture: a focus `jibri-recording-status` presence and one hidden-domain presence, feeding the recorder conformance tests. Not required by this record alone.

## Open questions

none
