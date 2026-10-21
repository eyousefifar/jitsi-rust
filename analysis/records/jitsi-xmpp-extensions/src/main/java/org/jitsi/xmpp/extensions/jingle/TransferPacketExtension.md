---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/TransferPacketExtension.java
lang: java
loc: 138
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["transfer@urn:xmpp:jingle:transfer:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-transfer.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferredPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `transfer` element of XEP-0251 (Jingle Session Transfer): names the transfer's source JID (`from`), target JID (`to`), and the session id (`sid`) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferPacketExtension.java:23-55).

## In the system

Registered at JingleIQProvider.java:174-178 alongside its sibling `transferred`. A repo-wide grep finds no producer or consumer in jicofo, jitsi-videobridge, jibri, or jigasi: Jitsi does not implement jingle transfer. The class exists so the model is complete and clients' stanzas parse (R-pr-003).

## Behavior notes

1. Element `transfer`, namespace `urn:xmpp:jingle:transfer:0` (TransferPacketExtension.java:35-45).
2. Attributes: `from`, `sid`, `to` (TransferPacketExtension.java:40-55). All stored as strings in the generic attribute map.
3. `getFrom`/`getTo` parse the attribute into a `Jid` with `JidCreate.from` and return null on `XmppStringprepException` (TransferPacketExtension.java:70-80, 117-127). Lenient by design: a malformed JID reads back as absent, it never throws.
4. `setFrom`/`setTo` put the Jid object into the attribute map, which stringifies on serialization (TransferPacketExtension.java:87-90, 134-137; unverified for the exact toString path through AbstractPacketExtension).

## Rust design

`struct Transfer { from: Option<Jid>, sid: Option<String>, to: Option<Jid> }` in `crates/protocol`, where `Jid` is the crate's XMPP JID type with an infallible-or-None parse helper matching fact 3. Port the model for R-pr-001 completeness; no server logic consumes it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Unused element; parse-tolerance only. |

## Tests and fixtures

No upstream test. One round-trip case in a `jingle/session-transfer.xml` fixture: valid `from`/`to`/`sid`, plus one malformed `from` asserting the lenient-null read (fact 3, R-pr-002).

## Open questions

- none.
