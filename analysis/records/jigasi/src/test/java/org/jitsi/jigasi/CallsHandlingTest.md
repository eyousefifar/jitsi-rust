---
id: jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/CallsHandlingTest.java
lang: java
loc: 707
kind: test
priority: 2
target: sip
subsystem: sip.callcontrol
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallPeerStateListener.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallStateListener.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/OutCallListener.java]]"

---
## Purpose

The main jigasi integration suite: incoming/outgoing SIP calls through the gateway, focus loss, call control dial IQs, tracing, and multi-call.

## In the system

Boots OSGi with the mock protocol fakes, then drives `SipGateway` end to end with `MockJvbConferenceFocus` in the room.

## Behavior notes

1. Incoming SIP call with a room name: the gateway joins the JVB room, gets the focus invite, and bridges both calls; the outgoing SIP call is the reverse flow (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:133-238).
2. Focus leaving right after invite: with `jvbInviteTimeout=-1` the SIP call ends (no resume); with the default timeout the SIP call continues while the XMPP call ends (resume support) (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:269-333).
3. A dial IQ without a room name throws; with no gateway registered, both SIP and transcription dials answer `not_acceptable` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:437-497).
4. A SIP INVITE carrying a W3C traceparent header joins the upstream trace (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:498-533).
5. The default JVB room property applies when the INVITE carries none (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:534-580).
6. Three simultaneous SIP calls create three joined sessions and hang up cleanly (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:581-649).
7. With no focus in the room, the gateway leaves after the invite timeout (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:650-707).

## Rust design

Port as the top integration suite of `crates/sip`: a fake SIP endpoint plus fake focus plus the real gateway actor. The invite-timeout/resume semantics (points 2 and 7) are visible to SIP peers and must match.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the call/room/timeout sequences above; needs the mock MUC and telephony doubles ported as harness actors.

## Open questions

none.
