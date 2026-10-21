---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProvider.java
lang: java
loc: 97
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["startmuted@http://jitsi.org/jitmeet/start-muted"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProviderTest.java"]
fixtures_needed: ["xmpp/startmuted.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
---

## Purpose

Hand-written Smack parser for [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java]]. It reads the `audio` and `video` attributes of the `startmuted` element (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedProvider.java:44-96).

## In the system

Registration is explicit and duplicated: jicofo calls `StartMutedProvider.registerStartMutedProvider()` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:157) and jigasi does the same at bundle start (jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java:203-205). Unlike most package parsers, it extends `ExtensionElementProvider` directly, not SafeParse or DefaultPacketExtensionProvider.

## Behavior notes

1. The parser never checks the namespace; any element named `startmuted` parses regardless of xmlns (StartMutedProvider.java:56-75 matches on element name only). The Rust port should keep this tolerance, since stock clients may send the presence form without a namespace.
2. Attributes parse with `Boolean.parseBoolean` (:64-69); a missing attribute reads as false, and both attributes are always set on the model (:71-72).
3. The loop ends on the matching END_ELEMENT (:77-89); nested or sibling elements named `startmuted` would end parsing early. No known sender produces that shape (unverified).
4. Parse never fails: there is no error path, and a malformed element still returns an extension with both flags false (:48-95).

## Rust design

Fold into `fn parse_start_muted(...)` on the `StartMuted` model in `crates/protocol`. Match by local name and ignore namespace (fact 1); return defaults rather than errors (fact 4) so a malformed element behaves like upstream. Add a unit test from StartMutedProviderTest.java.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: two attribute reads per element; the shared stanza parser already does the dispatch. |

## Tests and fixtures

Port StartMutedProviderTest.java:30-51. Fixture set `xmpp/startmuted.xml` (see the StartMutedPacketExtension record) covers the parse cases.

## Open questions

none.
