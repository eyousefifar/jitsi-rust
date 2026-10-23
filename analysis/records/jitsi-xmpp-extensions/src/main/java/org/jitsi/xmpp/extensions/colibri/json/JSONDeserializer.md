---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java
lang: java
loc: 666
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["colibri v1 json bridge (unused)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

Jackson-based JSON-to-XML-extension converter for colibri v1 transport pieces (candidates, fingerprints, payload types, sources, websockets) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:23-666).

## In the system

Zero consumers: no imports in jitsi-videobridge, jicofo, jigasi, or jibri (grep 2026-10-22). The live JSON path is the colibri2 Kotlin pair (`Colibri2JSONDeserializer` used by jvb's REST colibri v2 at jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java:112). This v1 pair predates it.

## Behavior notes

1. Attribute typing rule: JSON strings become XML string attributes, booleans/numbers stringified; object and array nodes are skipped as attribute candidates (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:30-46).
2. A websocket entry equal to the literal string `active` means "this bridge accepts incoming WS connections" (`setActive(true)`); any other string is a URL (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:76-90).
3. `deserializeSource` accepts a bare number/text (SSRC only) or an object (`ssrc`, `name`, `videoType`, `rid`, `parameters`); an unparseable SSRC silently drops the source (returns null) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:396-466).
4. `deserializeSourceGroup` requires non-empty textual `semantics` and a non-empty `sources` array, else yields null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:475-540).

## Rust design

Drop. Dead code with a live successor in the corpus (see links). If a v1 REST JSON path is ever needed, reuse the colibri2 Kotlin design's Rust equivalent with facts 2-4 as parity notes.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
