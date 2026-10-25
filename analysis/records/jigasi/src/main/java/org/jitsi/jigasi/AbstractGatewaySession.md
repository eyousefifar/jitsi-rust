---
id: jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java
lang: java
loc: 478
kind: source
priority: 1
target: sip
subsystem: sip.session
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["rayo/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewaySessionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/GatewaySessionAsserts.java]]"
---
## Purpose

`AbstractGatewaySession` is the base class for one bridged call: one SIP (or transcription) leg paired with one JVB conference leg. It owns the `CallContext`, owns the `JvbConference` instance, defines the callback surface `JvbConference` drives (invited, started, stopped), and tracks the cumulative participant count for stats.

## In the system

Subclasses are `SipGatewaySession` (jigasi:.../SipGatewaySession.java:53) and `TranscriptionGatewaySession` (jigasi:.../TranscriptionGatewaySession.java:49). Gateways create sessions: `SipGateway.createOutgoingCall` constructs one and calls `createOutgoingCall()` (jigasi:.../SipGateway.java:183-189), which constructs the `JvbConference` and starts it (jigasi:.../AbstractGatewaySession.java:121-130). `JvbConference` holds the session and calls the abstract callbacks plus the notify methods (jigasi:.../JvbConference.java:464-480, 1137, 1784, 694, 727). `GatewaySessionListener`s observe it; `AbstractGateway` itself is one such listener (jigasi:.../AbstractGateway.java:40-41).

## Behavior notes

1. Fields: `gateway`, `callContext`, `jvbConference`, listener list, `participantsCount`, `gatewayMediaDropped`, `focusResourceAddr` (jigasi:.../AbstractGatewaySession.java:44-83).
2. `focusResourceAddr` comes from `org.jitsi.jigasi.FOCUS_RESOURCE`, default "focus" (jigasi:.../AbstractGatewaySession.java:75-76, 98-99). It identifies the focus occupant used to accept calls (jigasi:.../JvbConference.java:1712-1723) and to detect focus departure (jigasi:.../JvbConference.java:1490-1496).
3. `createOutgoingCall()` throws `IllegalStateException` if a conference already exists; then constructs `JvbConference(this, callContext)` and starts it (jigasi:.../AbstractGatewaySession.java:121-130). One session owns at most one `JvbConference` at a time.
4. `hangUp()` stops the `JvbConference` only (jigasi:.../AbstractGatewaySession.java:232-238). The SIP leg hangup is subclass work.
5. Abstract callbacks driven by `JvbConference`: `onConferenceCallInvited(Call)` (184-184), `onConferenceCallStarted(Call)` returning an `Exception` (194-194), `onJvbConferenceStopped(jvbConference, reasonCode, reason)` (204-205), `onJvbConferenceWillStop(...)` (214-215). Optional hooks: `onJvbCallEnded` (221), `onJvbCallEstablished` (227).
6. `notifyJvbRoomJoined` adds the current member count to `participantsCount` and fires `onJvbRoomJoined` on all listeners (jigasi:.../AbstractGatewaySession.java:274-289). This is the moment the gateway registers the session as active (jigasi:.../AbstractGateway.java:193-202).
7. `participantsCount` is cumulative over the session: +1 on each member join (jigasi:.../AbstractGatewaySession.java:348-351); member left deliberately does not decrement (362-368). Stats-only semantics; do not "fix" in the port.
8. `notifyOnLobbyWaitReview` and `notifyConferenceLive` fan out to listeners (298-310, 315-327).
9. `handleMaxOccupantsLimitReached` is an empty hook the `JvbConference` calls when the MUC join fails with `service_unavailable` (jigasi:.../AbstractGatewaySession.java:334-335; jigasi:.../JvbConference.java:1258-1267).
10. Abstract identity methods every subclass must implement: `getMucDisplayName()` (399), `isTranslatorSupported()` (408), `getDefaultInitStatus()` (416), `hasCallResumeSupport()` (477). Resume support decides whether an XMPP drop keeps the SIP leg alive (jigasi:.../JvbConference.java:1313-1330).
11. `gatewayMediaDropped` is a public flag subclasses set; the health check reads `isGatewayMediaDropped` (jigasi:.../AbstractGatewaySession.java:70, 454-457).
12. Listener add/remove dedupes and copies the list before firing, same pattern as the gateway (245-265, 279-289).
13. `getMeetingUrl`, `getJvbChatRoom`, `isInTheRoom` all delegate through the nullable `jvbConference` (147-168).

## Rust design

A `GatewaySession` trait: `call_context()`, `muc_display_name()`, `is_translator_supported()`, `default_init_status()`, `has_call_resume_support()`, plus the `JvbConference`-side callbacks as an enum `ConferenceEvent` delivered to one method (`OnInvited(JingleCall)`, `OnStopped { reason_code, reason }`, `OnWillStop`, ...). The trait object lives behind `Arc` in the gateway registry and inside the session's `JvbConference` actor.

Each session is one tokio task (the actor) owning its `JvbConference` handle and its SIP leg; `createOutgoingCall` becomes spawning the task with the conference start request. `participantsCount` is an `AtomicU64`-free plain field inside the actor (all mutations already serialize through the xmpp queue upstream). The cumulative-on-left semantics of fact 7 is ported literally and documented, because stats dashboards depend on it.

The listener fan-out becomes the session's own `broadcast::Sender<SessionEvent>`; the gateway subscribes. This keeps `AbstractGateway.onJvbRoomJoined` behavior (registry insert on join) with no shared mutable listener list.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fold the three listener fan-outs into one broadcast send | Removes the per-event list copy and the nested locking | low | Checklist item 1 and 3: one allocation and one lock per lifecycle event, not per message |

Checklist (docs/10#5): 1. allocations: per lifecycle event, small. 2. copies: listener-list copies, removed above. 3. locks: listener mutex per event, folded away. 4. syscalls: none, pure state machine. 5. at 10x: N/A, per-session cost only. 6. techniques: async state machine; no packet-path technique applies (no media or stanza bytes here).

## Tests and fixtures

`CallsHandlingTest` covers the outgoing-call lifecycle through this class against `MockJvbConferenceFocus` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170, 240-330), including the focus-left behavior for both resume modes (300-330), which pins facts 2 and 10. Same `rayo/` fixture set as the `AbstractGateway` record.

## Open questions

1. `onConferenceCallStarted` returns an `Exception` with an upstream FIXME "is this still needed?" (jigasi:.../AbstractGatewaySession.java:190-194); check the two subclasses before deciding the Rust signature. blocked: not answerable from the corpus; needs port-time verification
2. Whether any caller depends on `getParticipantsCount` counting the focus; `Statistics` uses it (jigasi:.../Statistics.java:493-537), confirm exact metric semantics in that record. blocked: not answerable from the corpus; needs port-time verification

## 