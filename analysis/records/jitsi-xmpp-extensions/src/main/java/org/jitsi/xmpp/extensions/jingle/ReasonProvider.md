---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java
lang: java
loc: 94
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["reason@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-terminate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

Parses the `reason` element into a `ReasonPacketExtension` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java:27-32).

## In the system

Never registered in `ProviderManager`. `JingleIQProvider` instantiates one and calls it from inside its own IQ parse when the child element is `reason` (JingleIQProvider.java:291, 321-325). So the class only ever runs on a `reason` child of a `jingle` IQ.

## Behavior notes

1. Parse loop over children: the first START_ELEMENT becomes the reason, whatever its name; a parse failure there is deliberate ("let the parse exception fly") (ReasonProvider.java:66-74).
2. A subsequent `text` element is parsed as character data (ReasonProvider.java:75-79).
3. Any other child is skipped without error (ReasonProvider.java:66-88).
4. The result always has `otherExtension = null`; this parser never builds the foreign-namespace child that ReasonPacketExtension.java:61-65 allows (ReasonProvider.java:90).
5. The parser consumes up to and including the `</reason>` END_ELEMENT (ReasonProvider.java:81-87).

## Rust design

Fold into the jingle IQ parser as `fn parse_reason(reader) -> Result<Reason, ParseError>` in `crates/protocol`. No provider object is needed; the dispatch caller is the jingle IQ parser itself (fact 1 above). Unknown child names after the first are ignored (fact 3), preserving forward compatibility (R-pr-003). An unknown first child is a hard parse error, matching upstream intent (fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once per session-terminate on a tiny element; parsing cost is negligible next to the IQ envelope. |

## Tests and fixtures

No upstream unit test. Cover through the `jingle/session-terminate.xml` round-trip fixture (ReasonPacketExtension record) plus one malformed-input case: a `reason` whose first child is unknown must fail the element, and a `reason` with a foreign child after `text` must parse with the child ignored.

## Open questions

- none.
