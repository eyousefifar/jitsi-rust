---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java
lang: java
loc: 555
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002]
touchpoints: ["generic extension element base"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/XmlStringBuilderPerfTest.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/extensions/RaiseHandExtension.java]]"
---
## Purpose

Base class for the legacy Java `AbstractPacketExtension` family: element name, optional namespace, an insertion-ordered attribute map, text content, and a child-extension list, plus `toXML` serialization (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:37-118). It is the model for the Rust "generic element" pattern, not a type to port literally.

## In the system

Subclassed by dozens of legacy extensions (jigasi's `RaiseHandExtension`, `VisitorsPromotionResponseExtension`, all coin/inputevt/jingleinfo classes). The Rust port replaces this inheritance with typed structs per element plus one `GenericElement` escape hatch; see the colibri2 Kotlin records for the modern pattern.

## Behavior notes

1. Attributes are a `LinkedHashMap<String,Object>` stored as strings; `setAttribute(name, null)` removes the attribute, and values are stringified at set time (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:93, 314-327).
2. `toXML` writes attributes in insertion order, then child extensions, then subclass content, then text; an empty child list plus empty text renders a self-closing tag, and text is XML-escaped (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:159-214).
3. `getAttributeAsInt` returns the default when absent but throws `NumberFormatException` on junk text — a latent parse crash upstream (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:390-415).
4. `getAttributeAsURI` wraps `URISyntaxException` in `IllegalArgumentException` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:429-448).
5. `setChildExtension` replaces all children of the same run-time type before adding; child lookup is type-based first-match (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:260-283, 530-554).
6. Attribute and child access is `synchronized` on the maps — a mutation-safe shared object, unlike Smack's immutable packets (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java:316-463).

## Rust design

Do not port the mutable base class. In `crates/protocol`: typed structs per element (serde-like field names map to attributes), and a `GenericElement { name, namespace, attrs: IndexMap<String,String>, text, children: Vec<Element> }` for the fallback path. Serialization order must match fact 2 for wire parity. Integer/URI attribute parsing returns `Result`, never a default-on-junk (fact 3 is an upstream defect we do not copy).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build serialized XML into one pre-sized `BytesMut` instead of `XmlStringBuilder` chaining | Removes per-stanza string concatenation copies | low | Checklist items 1-2: every stanza the focus or bridge emits passes through a serializer; docs/10 gate M5 (10k clients, join storm 500/s) multiplies the cost. |

## Tests and fixtures

No dedicated upstream test for this class. `tests_to_port` empty by design; round-trip coverage comes from the per-element tests listed in the consuming records (e.g. [MuteIq.md](../../kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.md)). Fixture: reuse the generic round-trip XML in `xmpp/`.

## Open questions

none.
