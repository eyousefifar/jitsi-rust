---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt
lang: kt
loc: 43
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
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java]]"
---

## Purpose

Two top-level builders for the IQs the focus sends as Jingle initiator: `session-initiate` and `transport-replace` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt:27-43).

## In the system

The only caller is `JingleSession`: `initiateSession` uses `createSessionInitiate` (jingle/JingleSession.kt:355) and `replaceTransport` uses `createTransportReplace` (JingleSession.kt:267). The client peer builds the same two shapes in lib-jitsi-meet (`JingleSessionPC`, record exists). The wire model is `JingleIQ` (jitsi-xmpp-extensions record).

## Behavior notes

1. `createSessionInitiate(from, to, sid, contents)` builds a `JingleIQ(SESSION_INITIATE, sid)`, sets `from`, `to`, `initiator=from`, `type=set`, and appends every content in order (jicofo:.../JingleUtils.kt:27-34).
2. `createTransportReplace(from, session, contents)` reuses the session's `sid`, targets `session.remoteJid`, sets `initiator=from` and `type=set`, and appends contents in order (jicofo:.../JingleUtils.kt:36-43).
3. Neither builder adds the BUNDLE `group` or source payloads; `JingleSession` adds those afterwards (JingleSession.kt:269-273, 356-360).

## Rust design

Two free functions on `crates/protocol` `JingleIq` values: `create_session_initiate(from, to, sid, contents)` and `create_transport_replace(from, session: &JingleSession, contents)`. Keep the attribute set exactly (facts 1-2); the session-initiate fixture gates the wire shape. No changes to behavior.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Two trivial builders called once per session lifecycle. Serialization cost is owned by `JingleIQ` (its record covers the serialize-once idea).

## Tests and fixtures

No upstream unit test exists for this file. `decision: port` rests on the fixture gate: `jingle/session-initiate.xml` must round-trip through the Rust builder with the exact attribute set and content order (facts 1-2), matching docs/04-protocol-reference.md.

## Open questions

none
