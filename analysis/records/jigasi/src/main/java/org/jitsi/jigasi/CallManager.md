---
id: jigasi:src/main/java/org/jitsi/jigasi/CallManager.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/CallManager.java
lang: java
loc: 694
kind: source
priority: 1
target: sip
subsystem: sip.calls
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/health/Health.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
---
## Purpose

`CallManager` is a static facade that moves blocking call operations (answer, hangup, invite, merge) off event threads onto a managed thread pool. It tracks pool saturation in a `healthy` flag that the health check reports, and keeps processing hangups on raw threads when the pool is dead so teardown can still proceed.

## In the system

`JvbConference` calls `hangupCall` on focus-left, connection failure, invite timeout, media-activity failure, and stop (jigasi:.../JvbConference.java:1493, 844, 706, 2764). `SipGatewaySession` and `TranscriptionGatewaySession` use it for their legs (jigasi:.../SipGatewaySession.java:424 area, unverified here; jigasi:.../TranscriptionGatewaySession.java:301 area). The pool comes from `Util.createNewThreadPool` (jigasi:.../CallManager.java:46; jigasi:.../util/Util.java). `Health` consults `CallManager.isHealthy` (jigasi:.../health/Health.java, unverified in this pass — see Open questions).

## Behavior notes

1. One static `ExecutorService` named `jigasi-callManager` serves everything (jigasi:.../CallManager.java:41-46). Every public method is `static synchronized` (90, 111, 377, 489-528), so submission is serialized.
2. `submit` catches `RejectedExecutionException`, logs, and flips `healthy` to false permanently until `restartPool` (68-82). `isHealthy` exposes it (55-58).
3. `acceptCall` submits an `AnswerCallThread`; when the submit failed it throws `OperationFailedException(INTERNAL_SERVER_ERROR)` so the caller can reject the incoming call (90-102).
4. `hangupCall(call, unloadAccount)` and `hangupCall(call, reasonCode, reason)` submit a `HangupCallThread` (489-528). When unhealthy, the reason variant runs the same runnable on a bare `new Thread`, trading unbounded threads for guaranteed teardown (517-527).
5. `HangupCallThread` collects all `CallPeer`s of the call (and optional conference/peer), hangs each up with the reason, and on `unloadAccount` unregisters the provider, unloads the account via the protocol factory, and removes the reconnect plugin property (598-671).
6. `inviteToConferenceCall` groups callees by provider and reuses one `Call` per provider inside a `CallConference` (184-295); jigasi only uses the XMPP-side invite path.
7. `mergeExistingCalls` puts locally-held peers off hold with a hard `Thread.sleep(400)` between peers (426-458). Not on the jigasi hot path.
8. `restartPool` shuts the pool down, waits 5 s, throws `TimeoutException` if not terminated, and builds a new pool; the healthy flag stays false for the process lifetime (one-way latch; no code path resets it) (682-693).

## Rust design

Replace the static pool with one bounded `mpsc::Sender<CallOp>` consumed by a small task set (docs/07 section 4: one task per concern, no busy loops). `CallOp::{Answer(call), Hangup { call, reason, unload_account }, Invite { callees, call }}`. `accept_call` awaits a `oneshot<Result<(), OpError>>` so the caller can map failure like fact 3. `hangup_call` is fire-and-forget; the session task observes completion through the SIP leg's own events.

The `healthy` flag becomes an `AtomicBool` (or a `watch` channel for the health endpoint) set on channel send failure. Tokio channels do not reject when full unless bounded; use `try_send` on a bounded channel so saturation is still observable, matching fact 2's semantics.

The unload-account path (fact 5) maps to the `sip` crate's account manager: unregister, drop credentials, clear reconnect state — same order, because the upstream comment pins the order (hangup first, then unregister) as exception-avoidance (637-641).

Drop `mergeExistingCalls` and the 400 ms sleep (fact 7) unless a port-level need appears; jigasi call paths never merge calls. Document as out-of-scope in the `sip` crate.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bounded channel with `try_send` replaces the unbounded pool | Saturation is visible and backpressured; no unbounded queue growth | low | Checklist item 3 and 5: at 10x calls, the upstream unbounded queue grows silently and the first signal is OOM, not rejection |
| Hangup as a task per call instead of pool tasks | No thread-per-hangup burst during mass teardown | low | Checklist item 5: a bridge or Prosody outage hangs up every session at once (fact 4's raw-thread fallback shows upstream hit this) |

Checklist (docs/10#5): 1. allocations: per operation, small. 2. copies: none of payload data. 3. locks: one static monitor per submit; the actor removes it. 4. syscalls: none here (SIP stack owns sockets). 5. at 10x: unbounded queue plus thread count break first; bounded channel fixes both. 6. techniques: async state machine; no packet-path technique applies.

## Tests and fixtures

`CallsHandlingTest` covers answer and hangup flows through real calls (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:133-238). Port plus a port-level test: submit-until-full marks unhealthy, hangups still drain (facts 2 and 4). No fixture needed; the record carries no wire touchpoints.

## Open questions

1. Where `Health` reads `CallManager.isHealthy()` and what it does with it (jigasi:src/main/java/org/jitsi/jigasi/health/Health.java not read in this pass); resolve when the `Health.java` record is written, because the port's health surface depends on it. resolved: see analysis/records/jigasi/src/main/java/org/jitsi/jigasi/health/Health.md (corpus complete)
2. Whether `restartPool` is ever called in production code (grep found no caller in `src/main` outside the class); if it is dead, the port keeps only the healthy flag. blocked: not answerable from the corpus; needs port-time verification

## 