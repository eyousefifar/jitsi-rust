---
id: jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/SipGateway.java
lang: java
loc: 238
kind: source
priority: 1
target: sip
subsystem: sip.gateway
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["rayo@xmpp:jitsi.org:protocol/rayo", "conference@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["sip/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/SipHealthPeriodicChecker.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewayListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/GatewaySessions.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/OSGiHandler.java]]"
---
## Purpose

`SipGateway` is the concrete gateway for the SIP leg. It owns the one registered SIP account, converts incoming SIP invites into `SipGatewaySession`s, and creates outgoing sessions when the focus dials out through `CallControl` (SipGateway.java:26-36, 183-225).

## In the system

`JigasiBundleActivator` constructs it when SIP is enabled, overrides `notifyCallEnded` to trigger auto-shutdown, and registers it as an OSGi service (JigasiBundleActivator.java:253-269). The activator also sets the provider on the first REGISTERED SIP account, once at startup and again on late registration (JigasiBundleActivator.java:317, 355). `CallControl.handleDialIQ` dials through `sipGateway.createOutgoingCall(ctx)` (CallControl.java:248) after `CallControlMucActivator` wires the two (CallControlMucActivator.java:116-125). `Health` probes `isReady` (Health.java:64), and `JvbConference` reads `PREVENT_AUTH_LOGIN` through `getSipAccountProperty` (JvbConference.java:1876-1877). Session lifecycle events flow through `AbstractGateway` (see its record, facts 2-5).

## Behavior notes

1. One SIP provider per gateway, set exactly once: a second `setSipProvider` throws `IllegalStateException` (SipGateway.java:103-108). Setting it wires the registration-state listener and the telephony `CallListener`, then starts `RegisterThread`, which calls `pps.register(new ServerSecurityAuthority(...))` on a fresh thread (110-113, 156-164; RegisterThread.java:59).
2. Direction tagging: `createOutgoingCall` adds header `JigasiCallDirection: out` to the call context before creating the session (183-192); the incoming path adds `JigasiCallDirection: in` (207-209). The header name and values are constants (41-51).
3. Outgoing flow is synchronous and unguarded: `new SipGatewaySession(this, ctx)` then `session.createOutgoingCall()` (187-189). The session then dials and joins the MUC via `JvbConference` (SipGatewaySession.java:648-653).
4. Incoming flow holds `syncRoot` for the whole accept path (200-224): a `CallContext` is built from the SIP provider, seeded with `DOMAIN_BASE_ACCOUNT_PROP` from the SIP account (207-213), attached to the `Call` via `setData` (214), and a session is created with the existing `Call` and parked via `initIncomingCall` (218-223).
5. Readiness: `fireGatewayReady` fires on `RegistrationState.REGISTERED` (115-126); `isReady` is provider-present and registered (170-175). `stop()` unregisters the provider and only logs on failure (84-97).
6. `callEnded` and `outgoingCallCreated` are no-ops; session removal happens through the session's own listeners (227-235).
7. The `syncRoot` lock carries an upstream `FIXME: fix synchronization` (64-66) and covers only the incoming path; the outgoing path is not serialized against it.

## Rust design

`SipGateway` becomes the `sip`-target instance of the `Gateway` trait from the `AbstractGateway` record: an actor task holding `SipConfig`, the registered `SipClient` handle, and the shared `GatewayCore` session registry. The provider's one-shot set (fact 1) becomes construction-time input; late registration arrives as an actor message that flips `ready` and broadcasts `Ready` (fact 5). Incoming SIP INVITEs from the SIP transaction layer arrive as the same enum message and spawn a `SipGatewaySession` actor pre-loaded with the `Call` handle equivalent (fact 4); the `syncRoot` critical section disappears because the actor processes messages one at a time, which also resolves the FIXME in fact 7.

Direction headers (fact 2) stay as exact `CallContext` extra headers; they are wire-visible in outgoing INVITEs and log lines. `RegisterThread` (fact 1) becomes a `tokio::spawn` around the register future with `ServerSecurityAuthority`'s semantics folded in (see its record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Actor message loop replaces the `syncRoot` monitor | No blocked SIP callback threads during session creation; ordering preserved | low | Checklist item 3: upstream serializes incoming calls on one object monitor (fact 4); the actor gives the same ordering with zero blocking |

Checklist (docs/10#5): 1. allocations: per call, not per packet; negligible. 2. copies: none on this path. 3. locks: the `syncRoot` monitor (facts 4, 7), removed by the actor. 4. syscalls: none here; SIP sockets live in the SIP client. 5. at 10x: 10 simultaneous incoming invites queue on `syncRoot` upstream; the actor handles them at message rate and each spawns its own session task. 6. technique: actor state machine (docs/09#3.2). This file touches no media bytes.

## Tests and fixtures

Port the `CallsHandlingTest` outgoing-call path (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170) which drives `createOutgoingCall` end to end with the mock SIP stack. Port-level tests: duplicate `setSipProvider` rejects (fact 1), direction header present in both paths (fact 2), incoming call seeds domain from account property (fact 4), `isReady` gates on registration (fact 5). Fixture: `sip/` INVITE capture with a `JigasiCallDirection` header, plus the registration fixture from the `ServerSecurityAuthority` record.

## Open questions

1. `maybeDoShutdown` semantics (JigasiBundleActivator.java:391) decide process exit when both gateways idle; the exact condition (no active sessions and no XMPP connection?) is `unverified` here. Resolve when porting the `JigasiBundleActivator` equivalent lifecycle module. blocked: deferred by design — resolve porting the `jigasibundleactivator` equivalent lifecycle module
2. Whether a SIP re-REGISTER cycle can ever call `setSipProvider` again upstream (fact 1 forbids it); the activator paths at 317 and 355 suggest startup-only. Confirm with a restart log trace. blocked: not answerable from the corpus; needs port-time verification

## 