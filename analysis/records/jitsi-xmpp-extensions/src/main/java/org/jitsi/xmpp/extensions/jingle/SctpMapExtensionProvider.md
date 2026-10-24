---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtensionProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtensionProvider.java
lang: java
loc: 61
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["sctpmap@urn:xmpp:jingle:transports:dtls-sctp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---
## Purpose

Parses `sctpmap` elements into `SctpMapExtension` instances (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtensionProvider.java:25-33).

## In the system

Registered for element `sctpmap` in namespace `urn:xmpp:jingle:transports:dtls-sctp:1` (JingleIQProvider.java:80-84). It is the only non-default entry in `JingleIQProvider`'s registration set; `ReasonProvider` is never registered (it is instantiated per-parse at JingleIQProvider.java:291). Everything else uses `DefaultPacketExtensionProvider`.

## Behavior notes

1. Attribute-only parse: port from `number` via `Integer.parseInt`, protocol as a raw string, streams from `streams` (SctpMapExtensionProvider.java:48-51).
2. The `streams` attribute is optional; a null or empty value leaves the field at its `-1` default (SctpMapExtensionProvider.java:52-56).
3. A non-numeric `number` throws `NumberFormatException` out of the provider; what Smack's safe-parse layer then does with the stanza is Smack behavior, not this file's (unverified; the effect is that a malformed sctpmap cannot crash the server).
4. If the element name or namespace does not match (dispatch should prevent this), the provider silently returns an empty extension (SctpMapExtensionProvider.java:45-57).
5. No child elements are read; any child is skipped by the caller's event loop semantics (unverified at this layer; the provider never advances past its own attributes).

## Rust design

A `parse_sctpmap(attrs) -> Result<SctpMap, ParseError>` function in `crates/protocol`'s jingle module. Malformed `number` returns an error that the jingle parser maps to "skip element, log" (R-pr-003), matching fact 3's de facto behavior without inheriting Smack's drop semantics. Empty-vs-absent `streams` both map to `None`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs at most once per session setup on three attributes. |

## Tests and fixtures

No upstream unit test. Cover via the sctpmap round-trip fixture in the SctpMapExtension record, plus one malformed-port case asserting the element is skipped and the session survives (fact 3).

## Open questions

1. Whether Smack's safe-parse drops the whole IQ or just the extension on a parse exception (fact 3). Resolve by reading jicoco's Smack setup once the xmpp crate work starts; mark the exact recovery behavior unverified until then. blocked: jicoco's Smack setup is not cloned; recovery behavior stays unverified until the xmpp crate port
