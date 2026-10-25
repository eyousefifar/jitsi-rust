---
id: jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/AbstractGateway.java
lang: java
loc: 384
kind: source
priority: 1
target: sip
subsystem: sip.gateway
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["rayo@xmpp:jitsi.org:protocol/rayo"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["rayo/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewayListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewaySessionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java]]"
---
## Purpose

`AbstractGateway` is the base class for the two jigasi gateways, `SipGateway` and `TranscriptionGateway`. It keeps the map from `CallContext` to the active `AbstractGatewaySession`, fires session add/remove/fail/ready events to `GatewayListener`s, and owns the two timeout defaults: the JVB invite timeout and the empty-call leave timeout. It is the observer side of `GatewaySessionListener`: sessions call back into it when they join a room.

## In the system

`JigasiBundleActivator` constructs both gateways and registers them as OSGi services (jigasi:.../JigasiBundleActivator.java:254-287). `CallControl` is the dial front door: `handleDialIQ` calls `createOutgoingCall(ctx)` on the selected gateway and `getSession(callResource)` for status IQs (jigasi:.../CallControl.java:234, 248, 323, 399-420). `CallControlMucActivator` wires gateways to `CallControl` and listens for session changes (jigasi:.../CallControlMucActivator.java:121-131). `Health` uses `addGatewayListener` for its readiness probe and `isReady` per gateway (jigasi:.../Health.java:77). The REST handler and `Statistics` read `getActiveSessions` (jigasi:.../HandlerImpl.java:177; jigasi:.../Statistics.java:493, 537). Sessions remove themselves through `notifyCallEnded` (jigasi:.../SipGatewaySession.java:424; jigasi:.../TranscriptionGatewaySession.java:301). `JvbConference` fires session failure through `gatewaySession.getGateway().fireGatewaySessionFailed` (jigasi:.../JvbConference.java:1272).

## Behavior notes

1. Generic bound `AbstractGateway<T extends AbstractGatewaySession>` and it implements `GatewaySessionListener<T>` so sessions can call back on join (jigasi:.../AbstractGateway.java:40-41).
2. The session map is `HashMap<CallContext, T>` guarded by `synchronized (sessions)` on every access (jigasi:.../AbstractGateway.java:88, 130-141, 158-168, 196-202, 224-235, 242-246). This needs `CallContext.equals/hashCode` from `DataObject` identity semantics; the Rust port must define the key explicitly.
3. `notifyCallEnded` fails the setup span ("call ended during setup"), removes the session under the lock, and fires `onSessionRemoved`; a missing entry logs an error and returns (jigasi:.../AbstractGateway.java:150-174).
4. `onJvbRoomJoined` inserts the session keyed by its call context and fires `onSessionAdded` (jigasi:.../AbstractGateway.java:193-202). A session is "active" only after the MUC join, not at `createOutgoingCall` time.
5. `getSession(Jid)` does a linear scan comparing `callResource` (jigasi:.../AbstractGateway.java:222-235). O(n) per status IQ lookup.
6. Config constants: `DEFAULT_JVB_ROOM_NAME` (52-53), `JVB_INVITE_TIMEOUT` (58-59), `DEFAULT_CALL_EMPTY_TIMEOUT` (64-65), `DISABLE_ICE` (72-73). Defaults are 30 s for invite and empty timeouts (78-83). Static getters/setters read and write the config service on each call (251-278).
7. `getDebugState` builds a JSON tree keyed by MUC display name, falling back to hash code, under the sessions lock (125-143).
8. Listener delivery copies the listener list under the lock and iterates outside it (312-382). Listeners are deduplicated on add (285-292).
9. `fireGatewaySessionFailed` and `fireGatewayReady` are package-private; only `JvbConference` (via the session's gateway) and the gateway subclasses use them (jigasi:.../JvbConference.java:1272; `SipGateway`/`TranscriptionGateway` call `fireGatewayReady` after registration, unverified in this pass).
10. Abstract surface: `stop()`, `isReady()`, `createOutgoingCall(CallContext)` (113-119, 184). Subclasses: `SipGateway` (jigasi:.../SipGateway.java:35-36) and `TranscriptionGateway` (jigasi:.../TranscriptionGateway.java:41-42).

## Rust design

A `Gateway` trait with `stop`, `is_ready`, `create_outgoing_call(ctx) -> SessionHandle` plus the session-registry behavior as a shared struct. One `GatewayCore<T>` struct holds `Mutex<HashMap<CallContextKey, SessionHandle>>` and a `GatewayEvents` broadcast. Events (`SessionAdded`, `SessionRemoved`, `SessionFailed`, `Ready`) go out on a `tokio::sync::broadcast` channel; the `CallControl` actor, health probe, REST, and stats each subscribe. This replaces the copy-on-fire listener loop while keeping the fan-out semantics.

Session identity: the port keys the map by a `CallContextKey` derived from `call_resource` (the 8-hex-digit resource, jigasi:.../CallContext.java:490-512). A `HashMap` lookup replaces the linear `getSession` scan; the observable behavior (same session found for the same resource) is unchanged.

Timeout defaults (30 s) become constants read once from config at startup. `DISABLE_ICE` maps to removing the ICE feature from advertised caps in the `sip` crate's XMPP client.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the linear `getSession` scan with a map keyed by call resource | O(n) to O(1) per dial-status IQ | low | Checklist item 5: at 10x sessions, CallControl status IQs scan all sessions on every poll |
| Broadcast channel instead of per-event listener-list copies | One allocation per event removed | low | Checklist item 1: control-plane events are per session lifecycle, not per packet; micro but free |

Checklist (docs/10#5): 1. allocations: per session lifecycle event only. 2. copies: the listener-list copy per event, removed above. 3. locks: one mutex per map access, all O(1) work, fine. 4. syscalls: none. 5. at 10x: the linear scan in fact 5 breaks first. 6. technique: async actor; no packet-path technique applies.

## Tests and fixtures

Port `src/test/java/org/jitsi/jigasi/CallsHandlingTest.java` cases `testCallControl`, `testCallControlNoRoomName`, `testCallControlGatewayDisabled`, `testMultipleTime` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:240-498); they drive the gateway registry through `CallControl` against a mock focus. Fixture `rayo/`: one dial IQ with `JvbRoomName` header and its result, shared with the `CallControl` record. This is the risk:medium gate.

## Open questions

1. Where exactly `fireGatewayReady` is called for each gateway; confirm in the `SipGateway`/`TranscriptionGateway` records before porting the readiness event. blocked: not answerable from the corpus; needs port-time verification
2. `HashMap<CallContext, T>` relies on `DataObject` identity for `equals`/`hashCode` (jigasi:.../AbstractGateway.java:88); confirm `DataObject` semantics from sip-communicator (not in `reference/`), so `unverified`. The port keys by call resource, which is behaviorally equivalent for all observed uses. blocked: not answerable from the corpus; needs port-time verification

## 