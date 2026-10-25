---
id: jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/SipGatewaySession.java
lang: java
loc: 1802
kind: source
priority: 1
target: sip
subsystem: sip.session
status: done
decision: port
risk: high
requirements: [R-fc-006]
touchpoints: ["rayo@xmpp:jitsi.org:protocol/rayo"]
rust_crates: [tokio, tracing, opentelemetry, serde_json, bytes]
perf_items: 3
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["sip/", "sip-info/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipCallTransformer.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SsrcRewriter.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/TracingUtil.java]]"
---
## Purpose

`SipGatewaySession` manages one SIP call and its pairing with one `JvbConference`. For dial-out it dials the SIP destination once the MUC side is ready; for dial-in it extracts room, password, tenant, and auth headers from the INVITE and joins that room. It forwards JVB-leg DTMF to SIP, exchanges control JSON over SIP INFO, and runs three media-liveness guards. Deep walkthrough: [SipGatewaySession-notes.md](SipGatewaySession-notes.md).

## In the system

`SipGateway` constructs it: outgoing without a `Call` (SipGateway.java:187-189), incoming with the pre-existing `Call` (SipGateway.java:218-223). The `JvbConference` drives its callbacks: `onConferenceCallInvited` (SipGatewaySession.java:505), `onConferenceCallStarted` (557), `onJvbConferenceStopped` (688), and the `notify*` hooks inherited from `AbstractGatewaySession` (see its record, facts 4-9). It calls `CallManager` for accept and hangup (565, 488-490), registers a `RequestListener` on the SIP leg's `OperationSetJitsiMeetTools` for `onJoinJitsiMeetRequest` (748, 881), and feeds `SoundNotificationManager` from MUC presence and peer state (1131, 1148, 1636).

## Behavior notes

1. Header names are account-configurable with fixed defaults: room pass `Jitsi-Conference-Room-Pass`, auth token `Jitsi-Auth-Token`, auth user id `Jitsi-User-ID-Token`, domain base `Jitsi-Conference-Domain-Base`, tenant `Jitsi-Conference-Domain-Tenant`, visitor `Jitsi-Visitor` (SipGatewaySession.java:64-176, 379-409).
2. Dial-in mapping: `onJoinJitsiMeetRequest` copies INVITE headers into the `CallContext` (room, password, domain, tenant, token, user id, MUC prefix, visitor flag) and joins the conference; a missing room header only logs (747-782).
3. The dial-in span `dial.in` joins the caller's W3C `traceparent` INVITE header and ends when the SIP leg reaches `CALL_IN_PROGRESS` (793-817, 1548-1555).
4. Dial-out injects extra INVITE headers through a transient call listener: the room name (header default `Jitsi-Conference-Room`) plus every `CallContext` extra header, numbered `EXTRA_HEADER_NAME.N` / `EXTRA_HEADER_VALUE.N` (606-645). The number dialed is `outboundPrefix + destination` (645).
5. Dial-out happens when the conference is NOT live: `notifyConferenceLive(false)` routes through `onConferenceCallStarted(null)` and falls through to `tele.createCall(...)` immediately (SipGatewaySession.java:599-645; trigger at 1239-1255; JvbConference.java:1244-1255 maps NOT_LIVE_ERROR_CODE to notifyConferenceLive(false)). `notifyConferenceLive(true)` only sends the SIP_CALL_IS_LIVE INFO (1226-1232) and never dials. The JVB leg joins later via the `this.sipCall != null` branch (572-597).
6. Incoming INVITEs with no room header wait 1 s in `WaitForJvbRoomNameThread` for the header, then fall back to the default-room property or hang up `BUSY_HERE` (1674-1727).
7. Answer matrix: incoming mode accepts the SIP call when the JVB invite lands (561-573); resume mode (SIP up, XMPP re-connected) accepts the JVB call and counts `totalCallsWithSipCallReconnected` once (576-597).
8. DTMF from the JVB leg forwards to the SIP peer via `OperationSetDTMF` start/stop; failures log only (987-1015).
9. Media-drop guard: `ExpireMediaStream` checks audio input every 2 s; past `SIP_MEDIA_DROPPED_THRESHOLD_MS` (default 10 s) it sets `gatewayMediaDropped`, bumps two stats, and optionally hangs up under `HANGUP_SIP_ON_MEDIA_DROPPED` (1448-1522, 199-220).
10. SIP heartbeat: when account property `HEARTBEAT_SECONDS` > 0, a JSON INFO heartbeat goes out every period; two beats without a response hang up `HANGUP_REASON_TIMEOUT` (1758-1801, 933-941). Responses arrive through `onJSONReceived` (852-857).
11. SIP INFO JSON ordering: `sendJson` queues under a lock while the call is absent or the queue is non-empty, and the queue drains in order at peer `CONNECTED` (1341-1359, 1647-1668). Lobby joined/left/allowed/rejected, visitors, and live notifications all ride this path (1184-1200, 1226-1256, 1364-1443).
12. Incoming SIP INFO JSON routes to `AudioModeration` unless it is a heartbeat; JSON for a foreign call is ignored (838-871).
13. Translator mode installs `SsrcRewriter` and `SipCallTransformer` on the audio stream, each with a `CONNECTED`-state retry when the stream is not ready yet (505-534, 908-931, 1037-1056, 1272-1293). `isTranslatorSupported` is true (1017-1021).
14. Teardown: SIP `CALL_ENDED` shows the peer reason string in MUC presence and delays `sipCallEnded` 5 s while still in the room, else tears down at once (1562-1602). `sipCallEnded` removes listeners, disposes the transformer, stops sounds, then stops the `JvbConference` or ends the session (708-745). Full state machine and thread inventory: sidecar sections 1-2.

## Rust design

One session actor task per call, per the `AbstractGatewaySession` design; this file fills in the SIP half. State: `enum SipLegState { Idle, Dialing, Ringing, Connected, Ended }` plus the conference handle; all fourteen behaviors above become total matches on actor messages, eliminating the five synchronization constructs (waitLock/waitThread, jsonToSendLock, the static `EXECUTOR`, the heartbeat pool, and the 5 s delay thread — see sidecar section 2).

- Header config (fact 1) is a plain `SipHeaderConfig` struct resolved once from account config.
- The three timers become `tokio` tasks with `CancellationToken`s tied to session drop: room-name wait as `sleep_until(1 s)` (fact 6), media-drop as a 2 s interval reading the media pipeline's last-input timestamp (fact 9), heartbeat as an interval with a miss counter (fact 10).
- The JSON send queue becomes an ordered `VecDeque` owned by the actor; sends flush on the `Connected` transition (fact 11). Same ordering, no lock.
- SIP INFO JSON wire bytes stay identical (facts 10-12); `SipInfoJsonProtocol` stays a module in `crates/sip`.
- DTMF forwarding (fact 8) maps to a DTMF event on the JVB-leg channel and a SIP INFO or RFC 2833 send depending on the SIP stack capability; the upstream op-set picks the negotiated method (`unverified` here, see open question 3). — blocker: needs live observation or the referenced external source

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Actor + owned queue replaces `jsonToSendLock`/`LinkedList` | Zero locks and zero list copies per JSON message | low | Checklist item 3: every send and drain takes the monitor and copies the list (fact 11) |
| Timers as tasks replace thread-per-timer | 3+ threads per call (heartbeat pool, wait thread, 5 s delay thread, shared executor slot) become 3 cheap tasks | low | Checklist item 5 at 10x: 500 calls park 500+ threads upstream (facts 6, 9, 10, 14); tasks scale at KB each |
| Single timestamp sample per media-check tick | The guard reads the clock once per 2 s instead of per packet | low | Checklist item 4: `getLastInputActivityTime` plus `currentTimeMillis` per tick (fact 9) is already coarse; keep it coarse |

Checklist (docs/10#5): 1. allocations: JSON objects per INFO message only, not per packet. 2. copies: the queue copy per drain (fact 11), removed. 3. locks: four (facts 11, 14; waitLock; callTransformer state), all inside the actor after the port. 4. syscalls: none here; sockets live in the SIP and XMPP clients. 5. at 10x: threads break first, then the static `EXECUTOR` serializing all sessions' media checks (facts 9; SipCallTransformer record). 6. technique: async state machine and timers-as-tasks (docs/09#3.2); no per-packet technique applies, media bytes are the transformers' records.

## Tests and fixtures

Port the `CallsHandlingTest` outgoing-call lifecycle (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170) plus the incoming-call cases that mock `OperationSetJitsiMeetTools`. Port-level tests: header-to-context mapping (fact 2), BUSY_HERE on missing room and no default (fact 6), JSON queue order and flush-on-connect (fact 11), heartbeat teardown after two misses (fact 10), media-drop stats and optional hangup (fact 9), visitor and live INFO messages (fact 11). Fixtures (risk: high gate): `sip/` INVITE captures carrying `Jitsi-*` headers and a `traceparent`; `sip-info/` JSON INFO bodies for lobby, visitor, live, heartbeat, and av-moderation types.

## Open questions

1. The SIP INFO content type and body encoding live in `SipInfoJsonProtocol` (jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java:114-158) and its exact on-wire `Content-Type` is `unverified` in this pass; capture one INFO before writing the `sip-info/` fixtures. blocked: needs live capture or deployment survey — not statically answerable
2. `CallManager.isHealthy` gating the dial-in hangup (fact: lines 542-548) is defined in the `CallManager` record; confirm the health flag wiring before porting the guard. blocked: not answerable from the corpus; needs port-time verification
3. Which DTMF method the SIP side negotiates (RTP telephone-event vs SIP INFO) is decided inside sip-communicator's op-set, outside `reference/`; `unverified`. Resolve from a captured DTMF exchange. blocked: port design decision (record the choice at implementation time)
4. Whether `CallPeerListener.thePeer` survives multi-peer SIP calls is `unverified`; upstream assumes `getCallPeers().next()` everywhere (885, 913, 1614). Confirm that jigasi never sees forked SIP calls. blocked: not answerable from the corpus; needs port-time verification

## 