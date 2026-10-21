---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleRequestHandler.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleRequestHandler.kt
lang: kt
loc: 90
kind: source
priority: 1
target: focus
subsystem: control.jingle
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["jingle@urn:xmpp:jingle:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
---

## Purpose

The per-session callback interface `JingleSession` invokes for every accepted incoming Jingle action. Each method returns an optional `StanzaError`; non-null becomes the IQ error response (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleRequestHandler.kt:29-87).

## In the system

The only real implementer is `Participant.JingleRequestHandlerImpl` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:381-588); it validates that the session is still the participant's active session and forwards sources to the conference. `NoOpJingleRequestHandler` exists only for Java callers (jicofo:.../JingleRequestHandler.kt:90-91). `JingleSession.doProcessIq` maps actions to these methods (jingle/JingleSession.kt:168-211).

## Behavior notes

1. Methods cover `source-add`/`source-remove`, `session-accept`, `session-info`, `session-terminate`, `transport-info`, `transport-accept`, and `transport-reject`; every one except `onTransportReject` returns an optional `StanzaError` (jicofo:.../JingleRequestHandler.kt:29-87).
2. Content-carrying actions receive the IQ's content list; session-info and session-terminate receive the whole IQ (jicofo:.../JingleRequestHandler.kt:36-81).
3. All methods have default no-op implementations, so a handler implements only what it needs (jicofo:.../JingleRequestHandler.kt:36-86).
4. The implementer checks session identity before acting and answers `item_not_found` when the session is stale (Participant.kt:382-388), and rejects `source-add` from visitors with `forbidden` (Participant.kt:390-394).

## Rust design

`trait JingleRequestHandler: Send + Sync` with default no-op async methods taking `&JingleSession` plus `&[Content]` or `&JingleIq`, returning `Result<(), StanzaError>`. `NoOpJingleRequestHandler` disappears: default trait methods cover it. Keep the exact action-to-method mapping from `JingleSession.doProcessIq` (facts 1-2) so wire behavior is unchanged.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. A virtual call per incoming Jingle IQ.

## Tests and fixtures

No upstream test for the interface itself. `decision: port` reason: it is a pure interface; behavior is exercised through the `JingleSession` and `Participant` ports.

## Open questions

none
