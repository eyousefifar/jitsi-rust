---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java
lang: java
loc: 164
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002]
touchpoints: ["generic extension provider"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
---
## Purpose

Reflective generic parser: instantiates a configured `AbstractPacketExtension` subclass, copies all attributes, then parses children through the Smack provider table until the root closes (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:34-163). The parse rules here define how the legacy extension family reads the wire.

## In the system

Used by providers across the legacy packages (coin, inputevt, jingleinfo). Each package constructs it with its concrete class; Smack's `ProviderManager` supplies child-element providers.

## Behavior notes

1. All attributes are copied verbatim by name at the root element before any child parsing (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:87-94).
2. Child elements are dispatched by `(elementName, namespace)` through the provider registry; an unknown child is logged and silently dropped, not an error (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:119-143).
3. After a known child parses, the child's namespace is force-set to the observed namespace when the child is an `AbstractPacketExtension` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:134-141).
4. Root-text: any `TEXT_CHARACTERS` event overwrites the text — concatenated chunks keep only the last (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:152-156).
5. Parsing ends at the first END_ELEMENT matching the root name; reflection failure to construct the class becomes `SmackParsingException` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:76-84, 145-151).

## Rust design

`crates/protocol` has one `parse_generic<T: Element>(input) -> Result<T, ParseError>` driven by a static `provider(element, namespace)` table (a `phf` map or match), not reflection. Facts 2-4 are the wire contract: unknown-child drop, last-text-wins, END-on-root-name. The `Smack.kt` parsing-exception callback (log-and-continue) is the connection-level policy, not this function's.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass borrowed parse with `Cow<'_, str>` attributes; skip FINEST log plumbing entirely | Removes per-child string allocs; upstream builds log strings even gated | low | Checklist items 1-2: this loop runs for every legacy stanza the server parses. |

## Tests and fixtures

No dedicated upstream test. Coverage rides the per-package provider tests listed in those records. Fixture: one XML with an unknown child plus text to pin facts 2 and 4 (`xmpp/generic-extension.xml`).

## Open questions

1. Whether any producer sends split text chunks (CDATA + text) — would resolve fact 4's real-world impact; check a stock-client capture. blocked: static analysis cannot answer CDATA/text chunking; needs a stock-client capture during the R-pr-002 conformance replay
