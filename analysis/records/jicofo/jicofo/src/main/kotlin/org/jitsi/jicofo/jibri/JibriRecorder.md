---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt
lang: kt
loc: 202
kind: source
priority: 1
target: focus
subsystem: control.jibri
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: ["<jibri> (http://jitsi.org/protocol/jibri)", "recording-status (http://jitsi.org/protocol/jibri)"]
rust_crates: [tokio, quick-xml, uuid]
perf_items: 0
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt"
fixtures_needed: ["jibri/", "muc-presence/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/RecordingStatus.java]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
---

## Purpose

The per-conference recording and live-streaming front end (docs/03-control-plane.md#2.1 row "Jibri", R-fc-009). It accepts moderator start/stop `<jibri>` IQs without a SIP address, owns at most one [jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java], and publishes session status to the MUC as `recording-status` presence.

## In the system

Constructed by `JitsiMeetConferenceImpl.start` when the recording jibri detector exists (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:446-453); `shutdown()` stops the session when the conference stops (JitsiMeetConferenceImpl.java:509). IQs arrive through `BaseJibri.handleJibriRequest` (see [jicofo:.../BaseJibri.kt] record). The jibri-side peer is the [jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt] record.

## Behavior notes

1. Single-session invariant: `getJibriSessionForMeetIq` always returns the one current session (or null), so `BaseJibri` treats any START while active as `unexpected_request` (jicofo:.../JibriRecorder.kt:78; BaseJibri.kt:201-209).
2. `acceptType` rejects IQs carrying a SIP address — those belong to the SIP gateway (lines 69-73).
3. `handleStartRequest` validation (lines 92-101): a non-FILE mode without a stream id is `bad_request`; a stream id with FILE mode is `bad_request`.
4. Start flow (lines 102-119): a UUID session id, a `JibriSession` carrying stream id, YouTube broadcast id, display name, app data, rtcstats flag, and the room's recording params, then `start()`; success answers `JibriIq.createResult(iq, sessionId)`.
5. `StartException` mapping (lines 120-144): `AllBusy` -> `resource_constraint`, `NotAvailable` -> `service_unavailable`, `NotRetryable` (jibri refused, e.g. invalid RTMP URL — another jibri would refuse too) -> `bad_request`, anything else -> `internal_server_error`. The failed session is dropped (121).
6. `onSessionStateChanged` publishes the new status and clears the session when it reaches OFF (lines 152-165); unknown sessions are logged and ignored (157-160).
7. `publishJibriRecordingStatus` (lines 170-201) builds `RecordingStatus` with status, failure reason, session id, initiator on ON / terminator on OFF, and the recording mode (unless UNDEFINED), then `conference.setPresenceExtension` — focus MUC presence clients parse. A back-to-back stop race (session already null) skips publishing (173-178).
8. `shutdown` stops the session with a null initiator and clears it (lines 61-64).

## Rust design

`JibriRecorder` holds `session: Option<JibriSessionHandle>` inside the conference actor state; `handle_start` mirrors facts 3-5 exactly (validation, exception-to-stanza mapping). Status publication becomes a presence-extension update message on the conference's room task, preserving fact 7's field order. The OFF-transition clearing (fact 6) is a plain state write in the actor.

## Performance opportunities

none applies: recording start/stop is moderator-driven and rare; all work is control-plane messaging.

## Tests and fixtures

Port `JibriSessionTest` (drives start/stop/retry through the recorder) per the [jicofo:.../JibriSession.java] record. Fixtures: `jibri/` — a FILE-mode start IQ and its result, a STREAM-mode start with stream id + broadcast id, each `StartException` error response, a jibri status update turning OFF, and the resulting `recording-status` presence stanza; `muc-presence/` gates the presence shape.

## Open questions

none
