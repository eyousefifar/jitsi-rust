---
id: jigasi:src/main/java/org/jitsi/jigasi/GatewaySessionListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/GatewaySessionListener.java
lang: java
loc: 47
kind: source
priority: 1
target: sip
subsystem: sip.session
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
---
## Purpose

`GatewaySessionListener<T>` is the observer interface for session lifecycle: the MUC room was joined, the conference went live, and the session is waiting in the lobby. `AbstractGateway` implements it to register sessions; concrete gateways implement it for their leg logic.

## In the system

`AbstractGateway<T>` implements it so `onJvbRoomJoined` inserts the session into the registry (jigasi:.../AbstractGateway.java:40-41, 193-202). The session fires the events from `notifyJvbRoomJoined`, `notifyConferenceLive`, and `notifyOnLobbyWaitReview` (jigasi:.../AbstractGatewaySession.java:274-327). `SipGateway` also implements the typed listener for its own session handling (unverified here; confirmed as `AbstractGateway<SipGatewaySession>` subclass at jigasi:.../SipGateway.java:35-36).

## Behavior notes

1. Three methods, no defaults: `onJvbRoomJoined(T source)` (37), `notifyConferenceLive(boolean v)` (39), `onLobbyWaitReview(ChatRoom lobbyRoom)` (46). Unlike `GatewayListener`, every implementor must handle all three.
2. `onJvbRoomJoined` is the registration point: the gateway stores the session keyed by call context and starts health/REST visibility (jigasi:.../AbstractGateway.java:196-201).
3. `notifyConferenceLive(false)` arrives when the conference is not live and jigasi must join through the visitors queue websocket (jigasi:.../JvbConference.java:1245-1254); `true` after the queue admitted the call (jigasi:.../JvbConference.java:1139-1144).
4. `onLobbyWaitReview` fires when the session parked in the lobby MUC (jigasi:.../AbstractGatewaySession.java:298-310).

## Rust design

One `SessionEvent` enum (`JvbRoomJoined(SessionHandle)`, `ConferenceLive(bool)`, `LobbyWaitReview(LobbyRoom)`) on the session's broadcast channel, merged with the `GatewayListener` events into the same channel family designed in the `AbstractGateway` record. The mandatory-three-methods semantics disappear; subscribers that must react to all three (the gateway registry) match exhaustively, which the compiler enforces.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Shared event enum with `GatewayListener` on one channel | Single event path, no separate listener lists | low | Checklist item 1: one copy per event removed, two list structures become one |

Checklist (docs/10#5): 1. allocations: one list copy per event upstream. 2. copies: removed by the broadcast. 3. locks: listener mutexes removed. 4. syscalls: none. 5. at 10x: N/A. 6. techniques: async events; none of sections 2-4 apply.

## Tests and fixtures

`CallsHandlingTest` asserts room-joined behavior via `GatewaySessionAsserts` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170-238). Lobby and live events have no upstream test; add port-level tests with the `av-moderation/` and lobby fixtures when the `Lobby.java` record lands. No fixture required for this interface itself.

## Open questions

1. Confirm `SipGateway`'s own `GatewaySessionListener` implementation methods (which of the three it uses) when writing the `SipGateway` record. blocked: not answerable from the corpus; needs port-time verification

## 