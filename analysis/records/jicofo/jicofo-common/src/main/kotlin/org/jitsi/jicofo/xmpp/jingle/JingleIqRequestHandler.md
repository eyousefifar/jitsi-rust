---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt
lang: kt
loc: 69
kind: source
priority: 1
target: focus
subsystem: control.jingle
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["jingle@urn:xmpp:jingle:1"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt]]"
---

## Purpose

The IQ router for incoming Jingle stanzas: it keeps the sid-to-session map and routes each `jingle` IQ on any connection to its `JingleSession` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt:31-37).

## In the system

`XmppServices` constructs it over the visitor connections plus the client connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:113-115). `JingleSession.initiateSession` registers a session right before sending session-initiate (jingle/JingleSession.kt:372) and `terminate` removes it (JingleSession.kt:250). `Participant.createNewJingleSession` passes the handler into every session (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:369-379).

## Behavior notes

1. It subclasses `AbstractIqHandler<JingleIQ>` registered for `set` IQs only, element `jingle` in `urn:xmpp:jingle:1` (jicofo:.../JingleIqRequestHandler.kt:35-37).
2. The session map is a `WeakValueMap`: sessions vanish when nothing else references them, and dead entries are swept every 100 operations (jicofo:.../JingleIqRequestHandler.kt:41; jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt:26-46).
3. An IQ for an unknown sid gets a `bad_request` error response and a warning log (jicofo:.../JingleIqRequestHandler.kt:43-53).
4. A known sid delegates to `session.processIq`, which returns the `IqProcessingResult` (usually "accepted, no response yet" because the session queues the IQ) (jicofo:.../JingleIqRequestHandler.kt:55; JingleSession.kt:140-162).
5. `registerSession` warns when it replaces an existing sid (jicofo:.../JingleIqRequestHandler.kt:58-64).

## Rust design

Port as the jingle module's router: `HashMap<String, Weak<JingleSession>>` guarded by the connection's dispatch, or a strong `Arc` map with removal on terminate. Ownership note: Rust has no garbage-collected weak sweep, so the port must guarantee removal in `terminate` (the actual upstream cleanup path, fact: JingleSession.kt:250) and treat the weak map only as a safety net; a session present after terminate must answer `gone` per `JingleSession.processIq`, and an absent session answers `bad_request` (fact 3). Keep the replace warning (fact 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One hash lookup per incoming Jingle IQ (checklist items 1-5 are all trivial at this point in the path).

## Tests and fixtures

No dedicated upstream test; the routing rules are covered indirectly by `ParticipantInviteRunnableTest` and the mock connection (jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt). Port one unit test per fact 3, 4, and 5 against a fake session registry.

## Open questions

none
