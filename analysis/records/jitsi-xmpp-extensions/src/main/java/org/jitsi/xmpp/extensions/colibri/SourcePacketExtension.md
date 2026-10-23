---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java
lang: java
loc: 315
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-mx-010]
touchpoints: ["source@urn:xmpp:jingle:apps:rtp:ssma:0"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xmpp/source-ssma.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java]]"
---
## Purpose

The ssma:0 `<source/>` element as used in colibri v1 and legacy Jingle signaling: attributes `ssrc`, `rid`, `name`, `videoType`, plus `<parameter>` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:32-44). jicofo's typed `Source` model is the port anchor; this class is its wire form.

## In the system

11 imports across jicofo and jvb: source-signaling serialization and the colibri v1 source lists. Modern colibri2 uses the Kotlin `colibri2.MediaSource/SourceGroup` wrappers over the same ssma elements.

## Behavior notes

1. Namespace `urn:xmpp:jingle:apps:rtp:ssma:0`, element `source` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:33-34).
2. `setSSRC` masks to 32 bits and removes the attribute entirely for -1; `getSSRC` parses the string and throws `NumberFormatException` on junk (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:119-136).
3. `name`/`rid`/`videoType` setters remove the attribute on null — the attribute's absence carries meaning (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:95-116).
4. `sourceEquals` compares by SSRC when both have one, else by rid; never by name (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:226-239).
5. `copy()` deep-clones parameters via reflection and logs a failure for non-`AbstractPacketExtension` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java:241-261).

## Rust design

`crates/protocol::jingle::Source { ssrc: Option<u32>, rid: Option<String>, name: Option<String>, video_type: Option<String>, parameters: Vec<(String, Option<String>)> }`. Fact 2 becomes `Result` parse + attribute omission for absent; fact 4 is the `PartialEq` semantic (implement as a dedicated method, not `Eq`).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowed parse of attribute strings (`Cow`) in source lists | Removes 3-4 allocs per source per signaling round | low | Checklist items 1-2: large conferences re-send full source lists on every change (docs/02 source signaling). |

## Tests and fixtures

Fixture `xmpp/source-ssma.xml`: source with ssrc only, rid only, both absent, and a parameter child, pinning facts 2-4. jicofo's `SourceTest` vectors (already in the corpus) cover the typed semantics.

## Open questions

none.
