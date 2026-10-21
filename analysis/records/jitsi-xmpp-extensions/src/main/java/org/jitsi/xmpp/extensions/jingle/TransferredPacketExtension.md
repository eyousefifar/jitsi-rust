---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferredPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/TransferredPacketExtension.java
lang: java
loc: 46
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["transferred@urn:xmpp:jingle:transfer:0"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-transfer.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `transferred` element of XEP-0251: an empty container that wraps the side-initiated transfer notification (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferredPacketExtension.java:21-37).

## In the system

Registered at JingleIQProvider.java:180-184 next to `transfer`. No producer or consumer exists anywhere in the server stack (same repo grep as the transfer record). Jitsi does not implement jingle session transfer.

## Behavior notes

1. Element `transferred`, namespace `urn:xmpp:jingle:transfer:0` (TransferredPacketExtension.java:32-37).
2. No fields, no attributes, no children: the class only fixes the element name and namespace (TransferredPacketExtension.java:42-45). Its generic attribute map and child list stay empty but functional (AbstractPacketExtension inheritance).

## Rust design

A unit variant in the jingle payload enum (empty element, fixed name/namespace). Ported for model completeness (R-pr-001); nothing consumes it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Unused element; parse-tolerance only. |

## Tests and fixtures

No upstream test exists; that is the written reason for empty `tests_to_port`. One round-trip case in the `jingle/session-transfer.xml` fixture family (R-pr-002) pins the attribute set; the element has no server-side consumers, so round-trip is the whole contract.

## Open questions

- none.
