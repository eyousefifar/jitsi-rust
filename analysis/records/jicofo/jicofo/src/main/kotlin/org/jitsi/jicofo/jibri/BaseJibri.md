---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt
lang: kt
loc: 243
kind: source
priority: 1
target: focus
subsystem: control.jibri
status: done
decision: port
risk: high
requirements: [R-fc-009, R-fc-006]
touchpoints: ["<jibri> (http://jitsi.org/protocol/jibri)"]
rust_crates: [tokio, tracing, quick-xml]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt"
fixtures_needed: ["jibri/", "muc-presence/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriStats.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jibri/JibriIq.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt]]"
---
## Purpose

Base class shared by [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt] (one session at a time) and [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt] (many SIP sessions). It accepts or rejects conference `<jibri>` IQs, enforces the per-conference start rate limit, and dispatches START/STOP to [jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java] (docs/03-control-plane.md#2.1 row "Jibri", R-fc-009).

## In the system

Constructed only through its two subclasses from `JitsiMeetConferenceImpl.start` when detectors exist (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:446-460). The entry point chain: `JibriIqHandler` receives the IQ and calls `conference.handleJibriRequest` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JibriIqHandler.kt:61), the conference forwards to recorder then SIP gateway (JitsiMeetConferenceImpl.java:2583-2596), and each subclass inherits `handleJibriRequest` (BaseJibri.kt:73). It implements `StateListener` to receive session state transitions (BaseJibri.kt:55; [jicofo:.../JibriSession.java] record).

## Behavior notes

1. `handleJibriRequest` returns `NotProcessed` when `accept` fails, so the other gateway in the chain can try (jicofo:.../BaseJibri.kt:73-105, 103-104; JitsiMeetConferenceImpl.java:2588-2596).
2. Accepted work is queued on the chat room's XMPP task queue, which serializes it against member presence changes; a missing chat room answers `internal_server_error` (lines 76-81).
3. The queued handler wraps `doHandleIQRequest` in an OpenTelemetry span named `jibri.<action>` with client id and recording mode attributes; any exception answers `internal_server_error` and marks the span errored (lines 82-99). The response is sent fire-and-forget (`tryToSendStanza`) (line 100).
4. `accept` (lines 146-159): true when the IQ matches an active session that accepts it (`session.accept`), or when the IQ type matches (`acceptType`) and the IQ's bare from-JID equals the conference room name.
5. `acceptType` is abstract: recorder takes IQs without a SIP address, gateway takes IQs with one (JibriRecorder.kt:69-73; JibriSipGateway.kt:61).
6. `doHandleIQRequest` (lines 169-227) order: an IQ from a jibri with an active session goes to `session.processJibriIqRequestFromJibri` (172-176); moderator checks run when `enableModeratorChecks` — no role is `forbidden`, non-moderator is `not_allowed` (178-183, 229-240); START with no session goes through the rate limiter to `handleStartRequest` (185-199); START with a session answers `unexpected_request` ("Recording or live streaming is already enabled") (201-209); STOP for an unknown session is `item_not_found`, otherwise `session.stop(from)` (211-221); undefined/missing action is `bad_request` (223-226).
7. The rate limiter protects the shared jibri pool: a client repeating a failing request cannot empty it (lines 60-71). Rejections increment `JibriStats.startRequestRateLimited` and answer `resource_constraint` (190-198). Recorder and gateway each have their own budget (comment 64).
8. `JibriRequest` is an alias for `IqRequest<JibriIq>` (line 243).

## Rust design

A `trait JibriHandler` with `get_session_for_iq`, `sessions`, `handle_start`, `accept_type`, plus shared `fn handle_jibri_request` implemented once (generic over the trait). The room queue becomes part of the conference actor inbox: the IQ handler emits `JibriRequest` into the conference's ordered channel, removing the thread-pool hop (fact 2). Rate limiters become token buckets in the handler state. Error mapping stays an exact port of fact 6 — those stanza conditions are the wire contract clients see. Tracing spans map to `tracing` spans with the same names and attributes.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles record |
|---|---|---|---|
| Fold the two hops (ioPool `queueXmppTask` + per-conference dispatch) into one ordered actor message | One wakeup per jibri IQ instead of two; no per-request thread handoff | low | Checklist item 3: control-plane per-message work; jibri start/stop storms after a client reconnect burst hit this path |

No packet-path technique applies. What breaks first at 10x scale: nothing — jibri IQ volume is bounded by moderator actions.

## Tests and fixtures

Port `BaseJibriRateLimitTest` (drives `handleJibriRequest` against a fake connection, covers facts 6-7) and `JibriSessionTest` (start/stop through the subclasses). Fixtures: `jibri/` needs a start IQ (FILE mode, stream mode with stream id, SIP variant), the rate-limited error response, the `unexpected_request` response, a STOP, and a jibri-originated status update; `muc-presence/` covers the `recording-status`/`SipCallState` presence the subclasses publish. Risk high: fixtures are the review gate.

## Open questions

1. `IqProcessingResult.NotProcessed` propagation when neither gateway accepts — confirm `JibriIqHandler`'s fallback answer when the record for it is written. resolved: the JibriIqHandler record is in the corpus — its fallback answer for NotProcessed is documented there (corpus complete)
