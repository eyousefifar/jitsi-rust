---
id: jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/util/RegisterThread.java
lang: java
loc: 66
kind: source
priority: 1
target: sip
subsystem: sip.registration
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---

## Purpose

`RegisterThread` registers a `ProtocolProviderService` on its own thread, passing a `ServerSecurityAuthority` that carries an optional password so registration never blocks the caller (usually the OSGi start or XMPP event thread).

## In the system

Three constructors exist: `SipGateway.setSipProvider` (jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java:112), `JvbConference.setXmppProvider` for the throwaway XMPP account (jigasi:.../JvbConference.java:773), and `CallControlMucActivator` (jigasi:.../xmpp/CallControlMucActivator.java:243). The authority it builds is `ServerSecurityAuthority` (jigasi:.../util/RegisterThread.java:59; record exists).

## Behavior notes

1. `run()` calls `pps.register(new ServerSecurityAuthority(pps, password))` exactly once; `OperationFailedException` is logged and swallowed, so a failed registration is silent to the starter (jigasi:.../util/RegisterThread.java:55-65).
2. The thread is unmanaged: nothing joins it, nothing retries, and there is no callback on completion (jigasi:.../util/RegisterThread.java:30-65).
3. An optional password flows into the authority, which answers the protocol provider's callback; with null the authority falls back to its own resolution (jigasi:.../util/RegisterThread.java:48-52; see the `ServerSecurityAuthority` record).

## Rust design

`spawn_register(pps: ProviderHandle, password: Option<String>)` in `crates/sip`: a `tokio::spawn` around the register future with the `ServerSecurityAuthority` semantics folded in (the SipGateway record already plans this). Log-and-continue on failure (fact 1) stays, but the port should emit a registration-state event so the gateway can observe failure — behavior-visible via existing registration listeners, so no wire change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One thread per registration at startup; not a hot path. The async runtime task replaces the thread at zero cost |

Checklist (docs/10#5): not on a data path; one thread creation per gateway start upstream.

## Tests and fixtures

No upstream test targets this class. Port-level test: register failure logs and resolves the future instead of hanging; password passes through to the authority.

## Open questions

none
