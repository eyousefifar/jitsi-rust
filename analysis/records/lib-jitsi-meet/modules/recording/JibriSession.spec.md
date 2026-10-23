---
id: lib-jitsi-meet:modules/recording/JibriSession.spec.ts
repo: lib-jitsi-meet
path: modules/recording/JibriSession.spec.ts
lang: ts
loc: 652
kind: test
priority: 2
target: client
subsystem: client.recording
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/recording/JibriSession.spec.ts"]
fixtures_needed: ["jibri-iq/"]
links:
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
  - "[[lib-jitsi-meet:modules/recording/RecordingManager.ts]]"
  - "[[lib-jitsi-meet:modules/recording/recordingXMLUtils.ts]]"
---
## Purpose

Tests the client-side recording session model: state, error extraction from IQ responses, start/stop IQ handling, and the exact `<jibri>` IQ structure.

## In the system

Karma unit test with a mocked XMPP connection whose `sendIQ` is a spy that replays success and error responses (lib-jitsi-meet:modules/recording/JibriSession.spec.ts:212-531).

## Behavior notes

1. `_setErrorFromIq` accepts an `<error/>` child, a wrapped error element, plain strings like `'Not connected'`, and treats null/undefined as timeout (lib-jitsi-meet:modules/recording/JibriSession.spec.ts:104-210).
2. `start()` sets status to pending on success and maps 503 service-unavailable, 403 not-authorized, timeout, and string errors to the corresponding failure states (lib-jitsi-meet:modules/recording/JibriSession.spec.ts:213-421).
3. The start IQ is `<iq to="focusMucJid" type="set"><jibri action="start" recording_mode="file|stream" xmlns="http://jitsi.org/protocol/jibri">` with optional `app_data`, `you_tube_broadcast_id`, `streamid` attributes (lib-jitsi-meet:modules/recording/JibriSession.spec.ts:533-578).
4. The IQ namespace and attribute names are the wire contract with jicofo and jibri; `session_id` from the success response keys the session (lib-jitsi-meet:modules/recording/JibriSession.spec.ts:581-652).

## Rust design

The IQ shape belongs to `crates/protocol` (jibri extension, docs/04 section 3). Port the error-extraction rules and the start/stop flows as protocol tests plus a focus-side conformance fixture.

## Performance opportunities

None applies. A few IQs per recording session (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the `_createIQ` string assertions and the four error cases into `crates/protocol` jibri tests. Fixture `analysis/fixtures/jibri-iq/` holds the start/stop IQ XML.

## Open questions

none.
