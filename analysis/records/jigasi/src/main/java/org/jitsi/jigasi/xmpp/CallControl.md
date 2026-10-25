---
id: jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/xmpp/CallControl.java
lang: java
loc: 436
kind: source
priority: 1
target: sip
subsystem: sip.callcontrol
status: done
decision: port
risk: high
requirements: [R-fc-006]
touchpoints: ["Rayo `dial`/`ref`/`hangup`"]
rust_crates: [tokio, opentelemetry]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["rayo-dial/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlAuthorizationException.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/TracingUtil.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java]]"
---
## Purpose

`CallControl` is jigasi's Rayo call-control brain: it authorizes a `dial` IQ, extracts headers into the call context, starts the dial tracing span, and creates the outgoing session on the SIP or transcription gateway, answering with a `ref` URI (CallControl.java:34-40, 158-257).

## In the system

`CallControlMucActivator` constructs it once and feeds it the gateways as OSGi services appear (CallControlMucActivator.java:120-131, 174-216); its `DialIqHandler` and `HangUpIqHandler` are the only entry points (CallControlMucActivator.java:590-654, 783-788). The focus counterpart is the `JigasiIqHandler` dial relay (jicofo record, facts 5-6), which picks this instance from the brewery and forwards the dial. The Rayo elements come from jitsi-xmpp-extensions (`DialIq`, `RefIq`, `HangUp`, `HeaderExtension`).

## Behavior notes

1. Constants: `JvbRoomName` and `JvbRoomPassword` header names (CallControl.java:51-56), the transcription destination `jitsi_meet_transcribe` (68-69), and the `org.jitsi.jigasi.ALLOWED_JID` config for the single permitted caller JID (61-62).
2. `handleDialIq` authorizes first: the requester's bare JID must equal `allowedJid` when set; when unset it logs that requests are unsecured (CallControl.java:162, 332-344).
3. The header loop copies headers into the context: room name (malformed JID throws), room password, all other headers as extra headers; the `X-Traceparent` header is consumed locally instead (CallControl.java:173-208).
4. The `dial.out` span is parented from the IQ's `traceparent` extension, else from the `X-Traceparent` header; attributes are `client.id`, `room.id`, `ctx.id`, and `dial.type` (`transcription` or `sip`) (CallControl.java:272-290).
5. A valid span context is re-exported as an `X-Traceparent` extra header so it reaches the SIP INVITE (CallControl.java:294-303).
6. No `JvbRoomName` fails the span and throws (CallControl.java:212-216).
7. Destination `jitsi_meet_transcribe` requires the transcription gateway, else the reply is a `RefIq` result carrying `not_acceptable`; otherwise `TranscriptionGateway.createOutgoingCall` runs (CallControl.java:222-235). All other destinations go to `SipGateway.createOutgoingCall`, guarded the same way (236-249).
8. The success reply is `RefIq.createResult(iq, "xmpp:" + ctx.getCallResource())`, and the created session is returned through the one-element array out-parameter (CallControl.java:251-256).
9. `handleHangUp` re-checks authorization, finds the SIP session by the `to` call resource, throws when absent, hangs up, and returns a plain result IQ; transcription sessions are explicitly not handled (FIXME at 319-320) (CallControl.java:314-330).
10. `getSession` searches the SIP gateway first, then the transcription gateway (CallControl.java:399-410).
11. `addGatewayListener`/`removeGatewayListener` fan out to both gateways (CallControl.java:417-433).
12. The `ALWAYS_TRUST_MODE_ENABLED` flag only logs a MITM warning at construction (CallControl.java:119-129).

## Rust design

`CallControl` becomes a plain struct in `crates/sip` holding `Arc` handles to the SIP and transcription gateway actors plus the allowed JID. `handle_dial_iq` becomes an async function: authorize (facts 2-3), build the `dial.out` span from `crates/sip::tracing` (facts 4-5), then call the gateway actor's `create_outgoing_call` and await the session handle. Error handling is `Result<RefIq, CallControlError>`; the out-parameter array (fact 8) becomes the function's return tuple. Wire shape must not move: the `xmpp:<callResource>` ref URI, the `not_acceptable` results, and the header-to-INVITE mapping (fact 3, consumed by `SipGatewaySession` fact 4 of its record). Keep the fact 9 limitation (no transcription hangup) as a documented parity note.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the `toXML()` serialization inside dial error/debug paths | Removes stanza serialization per rejected dial | low | Checklist item 1: exceptions and error replies re-serialize the IQ for logs on the request path. |

Checklist (docs/10#5): 1. allocations: header loop and span attributes per dial only. 2. copies: none beyond stanza parsing. 3. locks: none here; upstream sync happens in the gateways. 4. syscalls: none; XMPP IO lives in the connection layer. 5. at 10x: a dial storm creates one session per request; the gateway actor is the bottleneck, not this file. 6. techniques: none from docs/10 sections 2-4 apply; this file touches no media bytes.

## Tests and fixtures

Port `CallsHandlingTest` dial cases (`testOutgoingSipCall` and friends, jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170) with `MockJvbConferenceFocus`, which drives the real dial path end to end. Fixtures (`rayo-dial/`, matching the focus-side record): a dial IQ with `JvbRoomName`/password/trace headers, the `RefIq` result with the `xmpp:` URI, the `not_acceptable` cases (fact 7), the unauthorized `forbidden` reply, and a hangup IQ. Risk high; fixtures are the review gate.

## Open questions

1. `RefIq.createResult` XML shape (uri attribute vs child) is defined in jitsi-xmpp-extensions `RefIq.java`; confirm exact attribute name when writing the `rayo-dial/` fixture. resolved: see analysis/records/jitsi-xmpp-extensions/src/main/java/org/jitsi/xmpp/extensions/rayo/RefIq.md (corpus complete)
2. Whether the focus ever relies on this instance receiving `hangup` directly on the brewery room JID rather than the rewritten room/nickname URI (fact 9 vs CallControlMucActivator facts 8-9). Resolve by replaying the focus dial flow. blocked: replaying the focus dial flow — not answerable statically in this pass

## 