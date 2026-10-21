---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt
lang: kt
loc: 157
kind: source
priority: 1
target: focus
subsystem: control.jibri
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: ["<jibri> (http://jitsi.org/protocol/jibri)", "sip-call-state (http://jitsi.org/protocol/jibri)"]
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
---

## Purpose

The per-conference SIP-gateway front end (docs/03-control-plane.md#2.1 row "Jibri", R-fc-009). Unlike the recorder it manages multiple simultaneous [jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]s, keyed by SIP address, and publishes each session's state as `SipCallState` presence.

## In the system

Constructed by `JitsiMeetConferenceImpl.start` when the SIP jibri detector exists (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:454-460); `shutdown()` stops and clears all SIP sessions on conference stop (JitsiMeetConferenceImpl.java:496). IQs arrive through `BaseJibri.handleJibriRequest` (see [jicofo:.../BaseJibri.kt] record).

## Behavior notes

1. `acceptType` accepts only IQs with a SIP address; without one they route to `JibriRecorder` (jicofo:.../JibriSipGateway.kt:61; JibriRecorder.kt:69-73).
2. Session lookup is by `iq.sipAddress` in a `HashMap<String, JibriSession>` (lines 56, 71), so a STOP reaches the right SIP call, unlike the recorder's single session.
3. `handleStartRequest` (lines 75-115): blank SIP address is `bad_request`; otherwise a UUID session id and a `JibriSession` with the SIP address, display name, rtcstats flag, and null recording parameters ("a SIP gateway session makes no recording", comment 88-89); the session is stored before `start()` and removed again on failure (92, 100).
4. `StartException` mapping matches the recorder: `AllBusy` -> `resource_constraint`, `NotAvailable` -> `service_unavailable`, `NotRetryable` -> `bad_request`, else `internal_server_error` (lines 101-110).
5. `onSessionStateChanged` publishes the new `SipCallState` and removes the session on OFF (lines 117-132).
6. `publishJibriSipCallState` (lines 141-156) sets state, failure reason, SIP address, and session id, then sets the presence extension on the chat room; one extension per active SIP session rides in the focus presence (comment 135-137).
7. `shutdown` stops every session (null initiator) and always clears the map (lines 63-69).

## Rust design

`HashMap<String, JibriSessionHandle>` in the conference actor state behind `JibriSipGateway`. Same start/stop flow as the recorder with the map keyed by SIP address; `get_session_for_iq` is the map lookup instead of the singleton. Presence publication per session follows fact 6; the actor emits one presence update per state change, preserving one `SipCallState` per active session.

## Performance opportunities

none applies: SIP dial-ins are moderator/user driven and rare; control-plane only.

## Tests and fixtures

Port `JibriSessionTest` (also covers SIP variants, per the [jicofo:.../JibriSession.java] record). Fixtures: `jibri/` — a SIP start IQ (with `sipAddress`) and result, a second concurrent SIP session, a STOP routed by address, each `StartException` response, and the resulting `SipCallState` presence.

## Open questions

none
