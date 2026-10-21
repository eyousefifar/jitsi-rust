---
id: lib-jitsi-meet:modules/xmpp/JingleSession.ts
repo: lib-jitsi-meet
path: modules/xmpp/JingleSession.ts
lang: ts
loc: 292
kind: source
priority: 0
target: client
subsystem: client.xmpp.jingle
status: done
decision: adapt
risk: low
requirements: [R-pr-001, R-cl-003]
touchpoints: ["jingle session-initiate/session-accept/session-terminate/transport-info (XEP-0166)", "source-add/source-remove (urn:xmpp:jingle:apps:sources)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionState.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
---

## Purpose

Abstract base class for one Jingle session (XEP-0166). It holds the identity and connection fields every implementation shares (`sid`, `localJid`, `remoteJid`, `isInitiator`, `state`), enforces the one-time `initialize` lifecycle, and declares the empty method contract that `JingleSessionPC` implements: `acceptOffer`, `addIceCandidates`, `addSources`, `removeSources`, `terminate` (modules/xmpp/JingleSession.ts:21-291). Behavior reference for the Jingle wire records in `crates/protocol` and the focus's session handling.

## In the system

The concrete subclass is `JingleSessionPC` only; `strophe.jingle.js` constructs it twice, for inbound calls (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:235-239) and for outgoing sessions (:338). `JitsiConference` owns exactly two sessions, JVB and P2P, and drives them through these methods (lib-jitsi-meet:JitsiConference.ts:1254-1297). `initialize` is called once with the room, RTC service, and `SignalingLayerImpl` (JingleSession.ts:197-218). The jingle wire format these sessions produce and consume is modeled by `JingleIQ` and its children in jitsi-xmpp-extensions (linked).

## Behavior notes

1. State machine: `state` starts `null`; `initialize` throws if it is not `null`, so a session object is single-use. After `initialize` the state is `PENDING` (`'pending'`, before session-accept) and moves to `ACTIVE`/`ENDED` in the implementation (JingleSession.ts:197-218; lib-jitsi-meet:modules/xmpp/JingleSessionState.ts:5-19). The three states mirror XEP-0166 session states.
2. Role is stored as a boolean `isInitiator`; `initiatorJid`/`responderJid` derive from it and the two jids (JingleSession.ts:62, 168-178). Jingle actions must match roles: the initiator sends session-initiate, the responder sends session-accept (unverified in this file; enforced in JingleSessionPC).
3. Trickle candidates can be batched ("dripping"): `usedrip` defaults to `true` and `dripContainer` buffers candidates between sends (JingleSession.ts:68-73, 131-136). The send timer lives in `JingleSessionPC` (unverified here).
4. The method contract maps one-to-one onto Jingle actions: `acceptOffer` handles an inbound `session-initiate`; `addIceCandidates` handles `transport-info` only (comment at JingleSession.ts:221-224); `addSources`/`removeSources` handle `source-add`/`source-remove`; `terminate` sends `session-terminate` with options `reason`, `reasonDescription`, `requestRestart` (ask jicofo for a new session), and `sendSessionTerminate=false` to skip the stanza when the connection is already gone (JingleSession.ts:227-290).
5. `terminate`'s `requestRestart` option documents a client-server contract: after a terminate, the client may ask jicofo to start a fresh session without leaving the room (JingleSession.ts:260-262).
6. All the stub bodies are deliberately empty (`{}`); every behavior fact about actual Jingle processing belongs to the `JingleSessionPC` record.

## Rust design

No port. For `crates/protocol` and `crates/focus` this file fixes the vocabulary: a session handle has identity (`sid`), role, and one of three states, and the actionable surface is exactly the five methods of fact 4. The Rust mirror for test tooling is `struct JingleSession { sid: String, local: Jid, remote: Jid, initiator: bool, state: SessionState }` with `enum SessionState { Pending, Active, Ended }` — the same shape jicofo's `JingleSession` uses (unverified; confirm in the focus records). The wire types themselves live in the jitsi-xmpp-extensions records (`JingleIQ`, transport, sources).

## Performance opportunities

none applies. State-holding base class; no per-message work, allocations, locks, or syscalls (JingleSession.ts has no logic, 186-290).

## Tests and fixtures

none upstream targets this file directly; `JingleSessionPC.spec.ts` (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts) covers the implementation. The fixture set `jingle/` (session-initiate with ICE transport, source-add/source-remove, terminate with reason) is defined by the `JingleSessionPC` record and the jitsi-xmpp-extensions jingle records.

## Open questions

none in this file. The open items (drip timer semantics, `requestRestart` wire form) belong to `JingleSessionPC.ts` and are tracked there.
