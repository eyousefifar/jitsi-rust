---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt
lang: kt
loc: 472
kind: source
priority: 1
target: focus
subsystem: control.jingle
status: done
decision: port
risk: high
requirements: [R-fc-004]
touchpoints: ["jingle@urn:xmpp:jingle:1", "json-message@http://jitsi.org/jitmeet", "client-version@http://jitsi.org/jitmeet", "traceparent"]
rust_crates: [tokio, quick-xml, tracing, rand, serde_json]
perf_items: 3
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt"]
fixtures_needed: ["jingle/session-initiate.xml", "jingle/transport-info.xml", "jingle/source-add.xml", "jingle/transport-replace.xml"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleRequestHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleStats.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/GroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/ClientVersionPacketExtension.kt]]"
---
## Purpose

The focus-side Jingle session with one client endpoint. It sends session-initiate, transport-replace, source-add/remove, transport-info, and session-terminate, and it processes the client's Jingle IQs through a per-session queue (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:87-102). The client peer is lib-jitsi-meet `JingleSessionPC`; the colibri2 wire records cite this class as the focus-to-client media signaling surface (docs/03-control-plane.md, R-fc-004).

## In the system

`Participant.createNewJingleSession` is the only constructor caller; it generates the sid, passes the MUC occupant JID as remote, the room's provider connection, and the JSON-sources flag from the participant's advertised capabilities (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:363-380). Incoming IQs arrive via `JingleIqRequestHandler` (jingle/JingleIqRequestHandler.kt:43-56). `ParticipantInviteRunnable` initiates sessions (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:369-394). The conference terminates sessions through `Participant.terminateJingleSession` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1187).

## Behavior notes

1. State machine `PENDING -> ACTIVE -> ENDED`, guarded only by the queue's single-threaded processing; `isActive` means exactly `ACTIVE` (jicofo:.../JingleSession.kt:103-104, 403).
2. `processIq` rejects a missing action with `bad_request` ("Missing 'action'"), rejects IQs after ENDED with `gone` ("session ended"), otherwise enqueues on the unbounded `PacketQueue` and answers "accepted, no response yet" (jicofo:.../JingleSession.kt:140-162).
3. Each queued IQ runs in an OpenTelemetry span parented by the IQ's `traceparent` extension, with initiator, responder, and sid attributes (jicofo:.../JingleSession.kt:60-85, 112-136).
4. `doProcessIq` dispatches on action (jicofo:.../JingleSession.kt:168-211): session-accept sets ACTIVE before the handler runs and marks ENDED when the handler errors (176-181); session-accept also captures the client's version extension (171-175); session-terminate always ends the session (186-188); ADDSOURCE/SOURCEADD and REMOVESOURCE/SOURCEREMOVE are aliases (199-204); any other action returns `feature_not_implemented` (206-210). The result or error IQ goes back through `tryToSendStanza` (213-219).
5. `terminate` sets ENDED, warns on double terminate, sends session-terminate through `JinglePacketFactory` only when previously not ENDED and `sendIq` is set, and unregisters from the router (jicofo:.../JingleSession.kt:222-251).
6. `replaceTransport` merges sources into contents (JSON or XML per `encodeSourcesAsJson`), adds the BUNDLE group and extra extensions, and blocks on the response; success means a `result` IQ (jicofo:.../JingleSession.kt:253-283).
7. `addSource`/`removeSource` are fire-and-forget; JSON mode wraps `{"sources":<compact>}` in a `json-message` extension (jicofo:.../JingleSession.kt:285-304, 336-394, 406-411).
8. `sendTransportInfo` publishes the bridge's new ICE credentials after a bridge ICE restart, on a single content named "audio"; the client applies credentials to the whole bundled transport (jicofo:.../JingleSession.kt:306-335).
9. `initiateSession` registers the session in the router before sending, adds the BUNDLE group, extra extensions, JSON sources when enabled, and the outbound `traceparent` (jicofo:.../JingleSession.kt:347-372). A response timeout counts as success so a slow client in a large conference does not fail the join; the session stays pending until session-accept (jicofo:.../JingleSession.kt:374-382).
10. XML source encoding folds sources into the existing audio and video contents, creating contents and `RtpDescription` as needed (jicofo:.../JingleSession.kt:414-472).
11. Out-of-state sends only log an error; they still send (jicofo:.../JingleSession.kt:264, 301, 332, 343).
12. Per-action counters live in `JingleStats` (jicofo:.../JingleSession.kt:149, 246, 275, 303, 334, 342, 373).

## Rust design

`struct JingleSession { sid, remote_jid, state: Mutex<State>, tx: mpsc::Sender<JingleIq>, connection: ConnectionHandle, handler: Arc<dyn JingleRequestHandler>, json_sources: bool }` in the `focus` crate, shared as `Arc`.

- The unbounded `PacketQueue` becomes a bounded `mpsc` channel with one consumer task per session, preserving in-order processing and single-writer state transitions (facts 1-4). Dropping the sender terminates the consumer.
- Sending: `connection.send_iq(iq) -> oneshot::Receiver<Option<Iq>>` replaces the blocking collector (Util.kt:69-76); `initiate_session` treats timeout as success and `replace_transport` requires a result, exactly as facts 6 and 9 state.
- Response ordering: `AcceptedWithNoResponse` plus the queued reply keeps the upstream two-phase answer (delayed result from the queue task). Keep fact 4's ACTIVE-before-handler ordering; source updates sent during `on_session_accept` depend on it.
- Trace context: read the `traceparent` extension into a `tracing` span parent (fact 3); attach the outbound extension only when a span is current (fact 9).
- Sources: `ConferenceSourceMap` gains `to_contents` (fact 10) and `json_message_extension` (fact 7) in `crates/protocol`/`focus`, gated by the same per-session flag chosen from the endpoint's `json-encoded-sources` capability (Participant.kt:380).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bounded per-session channel instead of `Integer.MAX_VALUE` queue (JingleSession.kt:112-113) | Backpressure instead of unbounded memory under client stalls | low | Checklist item 3: queue ops per message; a stuck client currently grows the queue without limit |
| Serialize each outgoing IQ once at send; upstream builds the XML tree and may call `toXML` again for error logs (JingleSession.kt:216) | One serialization per control message | low | Checklist items 1-2: per-message cost multiplied by source churn and join storms (docs/10 gate M5) |
| One consumer task per session with ordered replies, replacing shared-pool callbacks | Deterministic response order; fewer wakeups | low | Checklist item 6: async technique; observable behavior unchanged because replies already race upstream |

What breaks first at 10x scale: thousands of session consumer tasks is fine for tokio, but the shared connection becomes the bottleneck (see the XmppProvider record). None of S1-S8 applies: this file never touches media packets.

## Tests and fixtures

Port `ParticipantInviteRunnableTest` (jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt), which drives sessions through the mock `ColibriAndJingleXmppConnection` (jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt). Required fixtures: `jingle/session-initiate.xml` (BUNDLE group, sources, traceparent), `jingle/transport-replace.xml`, `jingle/transport-info.xml` (single audio content), `jingle/source-add.xml` in both XML and JSON-sources forms. Round-trip each against the Rust sender. Risk: high because stock clients must interop; fixtures are the review gate.

## Open questions

1. The exact reply timeout for `sendIqAndGetResponse` comes from the connection (`replyTimeout`, XmppProvider.kt:262-264); confirm the configured default when porting the config. Currently unverified in this record. resolved: replyTimeout = 15 s from config (reference.conf:157,186 via XmppProvider.kt:262-263); Util.kt:70-76 uses the connection property
2. Whether any deployed client relies on the ADDSOURCE/SOURCEREMOVE alias pair (fact 4) differing in namespace. Resolve by replaying stock-client captures (docs/08 section 8). blocked: needs stock-client captures (M2 replay)
