---
id: jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/JvbConference.java
lang: java
loc: 2907
kind: source
priority: 1
target: sip
subsystem: sip.conference
status: done
decision: port
risk: high
requirements: [R-fc-001, R-fc-002, R-fc-006]
touchpoints: ["conference@http://jitsi.org/protocol/jitsi-meet", "visitors@http://jitsi.org/protocol/visitors", "json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, tracing, opentelemetry, serde_json]
perf_items: 3
tests_to_port: ["src/test/java/org/jitsi/jigasi/CallsHandlingTest.java"]
fixtures_needed: ["conference-iq/", "muc-presence/", "visitors/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AudioModeration.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/GatewayListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/ServerSecurityAuthority.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sip/SipInfoJsonProtocol.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/sounds/SoundNotificationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/RegisterThread.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/visitor/WebsocketClient.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/TracingUtil.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/VisitorsPromotionResponseExtension.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_jigasi_invite.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java]]"
  - "[[jigasi:src/test/java/org/jitsi/jigasi/MockJvbConferenceFocus.java]]"
---
## Purpose

`JvbConference` is the MUC conference side of every jigasi session. It creates a throwaway XMPP account per call, joins the conference MUC, invites the focus with a `conference` IQ, answers the focus's Jingle invite as the JVB leg, and drives lobby, visitors, room-config, and media-activity handling. Deep walkthrough: [JvbConference-notes.md](JvbConference-notes.md).

## In the system

`AbstractGatewaySession.createOutgoingCall` constructs it and starts it (jigasi:.../AbstractGatewaySession.java:121-130). It calls back into the session (`onConferenceCallInvited`, `onJvbConferenceStopped`, notify methods) and into `CallManager` for hangups (jigasi:.../JvbConference.java:694, 727, 1784, 1493). It owns an `AudioModeration` for SIP sessions (473-480). `CallContext` supplies room, tenant, bosh, and span state. The `conference` IQ exchanged with the focus is [jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]; docs/03-control-plane.md#3 step 17 covers the dial flow this implements.

## Behavior notes

1. One throwaway XMPP account per call: resource is the call resource local part or a SIP-URI-derived nickname; account properties merge all `org.jitsi.jigasi.xmpp.acc.*` overrides (JvbConference.java:530-589, JvbConference.java:1835-2012).
2. All external callbacks funnel through `xmppInvokeQueue` and sends through `xmppSendQueue`, both unbounded, on one shared static pool (JvbConference.java:198-209, 481-522, 785, 1403, 1690, JvbConference.java:1800).
3. Join decorates MUC presence with nick, region, version stat, extra headers as an `initiator` extension, features, and statsId; the focus invite waits for its response so the focus joins first (JvbConference.java:951-1137, JvbConference.java:2062-2146).
4. Only calls from the focus resource are accepted; others get a 403 hangup; a duplicate call gets 200 "Call completed elsewhere" (JvbConference.java:1712-1731).
5. Visitor mode: the focus response may return a `vnode`; jigasi rebuilds its account against `<vnode>.meet.jitsi` with `&vnode=` on the BOSH URL, disables local audio transmission, and can be promoted back through a `VisitorsIq` handler that restores the original room (JvbConference.java:1068-1105, 1775-1779, JvbConference.java:2673-2779).
6. Demotion to visitor arrives as a `visitors` JSON message and rejoins with `requestVisitor` set (JvbConference.java:2368-2397).
7. Lobby: a `REGISTRATION_REQUIRED` join failure carries the lobby room JID; the session parks in the lobby and can later enter with a password received over SIP INFO (JvbConference.java:1170-1243, JvbConference.java:2195-2214).
8. Not-live conferences connect a websocket to the visitors queue service and wait for `notifyConferenceLive` (JvbConference.java:1245-1255, JvbConference.java:1139-1144).
9. Room config status 104 and room-metadata JSON messages update lobby state, single-moderator state, start-muted, and transcriber settings (JvbConference.java:1146-1159, 2248-2360, JvbConference.java:2624-2645).
10. Connection failure leaves the room, regenerates the call resource for the rejoin, and hangs up the JVB leg with 502; a SASL mismatch gives up and stops everything (JvbConference.java:815-846).
11. Focus leaving hangs up 502; a room with only jigasi (lobby case) makes them leave, after playing a sound on the SIP side (JvbConference.java:1488-1543).
12. Two stop timeouts use thread-per-timeout: the 30 s invite timeout before/without a Jingle invite, and the empty-room timeout for transcribers when only bots remain (JvbConference.java:2478-2619, JvbConference.java:1545-1559).
13. A 5 s media-activity check drops the call when the JVB leg never received audio (JvbConference.java:1823, JvbConference.java:2784-2852).
14. Bridge migration (`transport-replace`) leaves and rejoins the room (JvbConference.java:1650-1664). `stop()` tears down in a fixed order and unloads the account only when no JVB call was created (JvbConference.java:660-730).

## Rust design

One `JvbConference` actor task per session, replacing the two queues and the static pool (fact 2): a single `mpsc` command loop owns `started`, `muc_room`, `jvb_call`, lobby/visitor state. External events (XMPP client events, SIP leg events, timers) arrive as enum messages. This gives the ordering upstream approximates with `xmppInvokeQueue`, without thread parks.

The XMPP client (SASL, resource bind, MUC join, presence extensions) is the `focus`-style client stack reused by the `sip` crate (R-fc-001, R-fc-002). Account-per-call (fact 1) collapses to one shared XMPP client connection per gateway with per-call MUC resources; upstream needs an account per call only because sip-communicator couples connection to account. Wire shape stays identical: same resource format (jigasi:.../CallContext.java:490-512), same presence extensions, same `conference` IQ exchange.

Timers (facts 12-13) become `tokio::time::sleep_until` tasks with cancellation tokens. The blocking `StanzaCollector` waits in `inviteFocus` become awaited `oneshot` replies, per docs/09#3.2.

State machine mapping for facts 3-14 lives in the sidecar section 1; port it as an explicit `enum ConferenceState` (`Idle, Registering, Joining, Joined, InCall, Lobby, VisitorNode, Stopping`) so the reconnect and visitor transitions are total matches, not flag soup.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One actor task replaces two unbounded queues plus a shared pool | No parked pool threads; backpressure visible; per-session ordering guaranteed | low | Checklist item 3: every callback hops two queues upstream (fact 2); the actor does zero hops |
| Await-based IQ replies instead of `StanzaCollector` | Join no longer parks a queue thread for up to 15 s (Smack default, Main.java:269) | low | Checklist item 3: focus invite blocks a thread per join (fact 3); a dial storm parks one thread per pending call |
| Build the presence packet once per join and reuse for presence updates | One stanza serialization per presence change instead of reassembly | low | Checklist item 1-2: presence extensions reassemble per update; member-presence storms at 10x participants multiply this |

Checklist (docs/10#5): 1. allocations: per stanza, small; per-join decoration is bounded. 2. copies: JSON metadata parsed twice on some paths (config + push), fold to one. 3. locks: `jvbCallWriteSync`, `statusSync`, and timeout monitors all collapse into the actor. 4. syscalls: none here; sockets live in the XMPP client. 5. at 10x: the shared static pool and thread-per-timeout (facts 2, 12) break first; a 500-call dial storm parks 500 timeout threads plus queue threads. 6. techniques: async state machine (docs/09#3.2); no packet-path technique applies, this file touches no media bytes.

## Tests and fixtures

Port `CallsHandlingTest` cases `testOutgoingSipCall`, `testMultipleTime`, `testFocusLeftTheRoomWithNoResume`, `testFocusLeftTheRoomWithResume`, `testIncomingCallWithTraceparentHeader` (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:170, 240, 269-330, 498-520) with `MockJvbConferenceFocus`. Required fixtures (risk:high gate): `conference-iq/` (invite/result with `vnode` and `live=false` variants), `muc-presence/` (join presence with nick/features/initiator extensions, member-join/left presence, status 104), `visitors/` (promotion `VisitorsIq` set/result and a demote JSON message). Port-level tests: focus-only invite filter (fact 4), media-activity drop (fact 13), invite-timeout stop (fact 12).

## Open questions

1. `ChatRoomJabberImpl`, `ProtocolProviderServiceJabberImpl`, and the reconnect plugin live in sip-communicator, not `reference/`; the exact MUC join wire sequence (history request, max-stanzas) is `unverified` here. Resolve from a captured XMPP trace before writing `muc-presence/` fixtures. blocked: needs live capture or deployment survey — not statically answerable
2. Whether promotion (`VisitorIqHandler`) must keep the same XMPP resource after reconnecting to the main room; upstream injects `customusername` into the BOSH URL (2746), implying server-side session continuity. Confirm with the visitors component behavior in `crates/xmpp`. blocked: not answerable from the corpus; needs port-time verification
3. `Lobby.java` interaction details (sound notifications, password retry limits) are only sketched here; they land with the `Lobby.java` record. resolved: see analysis/records/lib-jitsi-meet/modules/xmpp/Lobby.md (corpus complete)

## 