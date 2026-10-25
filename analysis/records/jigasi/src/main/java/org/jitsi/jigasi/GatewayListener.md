---
id: jigasi:src/main/java/org/jitsi/jigasi/GatewayListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/GatewayListener.java
lang: java
loc: 54
kind: source
priority: 1
target: sip
subsystem: sip.gateway
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/HandlerImpl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

`GatewayListener` is the observer interface for gateway lifecycle: session added, removed, failed to establish, and gateway ready. All four methods have empty defaults, so consumers implement only what they need.

## In the system

`AbstractGateway` fires the four events from its listener list (jigasi:.../AbstractGateway.java:312-382). Consumers register through `addGatewayListener`: `CallControlMucActivator` (jigasi:.../CallControlMucActivator.java:124-130), `Health` (jigasi:.../Health.java:77), and the REST `HandlerImpl` (jigasi:.../HandlerImpl.java:177). `CallControl` exposes a fan-out `addGatewayListener` to both gateways (jigasi:.../CallControl.java:417-421).

## Behavior notes

1. Four default methods: `onSessionAdded(session)` (32-33), `onSessionRemoved(session)` (39-40), `onSessionFailed(session)` (46-47), `onReady()` (52-53). Defaults mean a listener can subscribe for one event only.
2. The interface javadoc says "listens for various `SipGateway` state changes" but the type is used by both gateways (jigasi:.../AbstractGateway.java:285-306; jigasi:.../CallControl.java:417-421).
3. Event payloads carry the raw `AbstractGatewaySession`, not a snapshot; listeners reach into session state on the firing thread (jigasi:.../AbstractGateway.java:321-324).
4. `onSessionFailed` fires on MUC join failure from `JvbConference` (jigasi:.../JvbConference.java:1272); `onReady` is fired by gateways after their SIP provider registers (unverified, see the `SipGateway` record).

## Rust design

The four methods become one `GatewayEvent` enum (`SessionAdded(SessionHandle)`, `SessionRemoved(..)`, `SessionFailed(..)`, `Ready`) delivered on a `tokio::sync::broadcast` channel per gateway, as designed in the `AbstractGateway` record. No separate trait: enum variants replace empty defaults, and a subscriber that ignores an event simply matches nothing. Event ordering per gateway is preserved by the single producing task.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Broadcast channel replaces listener-list copy per event | One allocation per event instead of one copy per event | low | Checklist item 1: lifecycle events are rare; the win is simplicity, not speed |

Checklist (docs/10#5): 1. allocations: one list copy per event upstream. 2. copies: same, removed. 3. locks: listener mutex, removed. 4. syscalls: none. 5. at 10x: N/A, tiny interface. 6. techniques: async events; no packet-path technique applies.

## Tests and fixtures

Covered by `CallsHandlingTest` through `CallControl` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:334-437): the mock focus and `GatewaySessions` helpers assert session add events. No dedicated fixture.

## Open questions

1. Confirm which implementation fires `onReady` and when, in the `SipGateway`/`TranscriptionGateway` records. blocked: not answerable from the corpus; needs port-time verification

## 