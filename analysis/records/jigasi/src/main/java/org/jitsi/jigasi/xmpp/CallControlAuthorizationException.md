---
id: jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlAuthorizationException.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/xmpp/CallControlAuthorizationException.java
lang: java
loc: 66
kind: source
priority: 1
target: sip
subsystem: sip.callcontrol
status: done
decision: adapt
risk: low
requirements: []
touchpoints: ["Rayo `dial`/`ref`/`hangup`"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---

## Purpose

`CallControlAuthorizationException` marks a Rayo request from a non-permitted JID. It carries the offending IQ and can produce the `forbidden` error reply directly (CallControlAuthorizationException.java:26-30, 62-65).

## In the system

`CallControl.checkAuthorized` throws it when the configured `ALLOWED_JID` does not match the requester's bare JID (CallControl.java:332-344). The MUC dial handler catches it and returns `getErrorIq()` as the IQ reply (CallControlMucActivator.java:644-647).

## Behavior notes

1. The constructor requires a non-null IQ and stores it (CallControlAuthorizationException.java:39-43).
2. `getErrorIq` builds an error response with condition `forbidden` from the stored IQ (CallControlAuthorizationException.java:62-65).
3. No message or cause is set; the error condition alone tells the requester why (CallControlAuthorizationException.java:29-65).
4. The only thrower is the outgoing-call authorization check; dial-in (SIP) never throws it (CallControl.java:332-344).

## Rust design

Fold into a `CallControlError` enum in `crates/sip`: a `Forbidden { iq_id }` variant whose `to_error_iq()` maps to the `forbidden` stanza error. Keep the wire shape identical: an IQ error result of type `error` with `<forbidden/>`, replying to the original id (fact 2). No dedicated exception type is needed once handlers return `Result`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Exception construction happens at most once per rejected dial; no hot path. |

## Tests and fixtures

No upstream test for this class. Decision `adapt` (folded into an enum). Coverage rides on the `CallControl` port-level tests: an unauthorized dial must get exactly a `forbidden` error IQ (fact 2), part of the `rayo-dial/` fixtures.

## Open questions

none.
