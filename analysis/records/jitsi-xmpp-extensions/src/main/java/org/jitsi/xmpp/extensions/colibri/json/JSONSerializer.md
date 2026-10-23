---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java
lang: java
loc: 629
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
---
## Purpose

Jackson-based extension-to-JSON converter, mirror of `JSONDeserializer`, for colibri v1 transport pieces (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:42-629). Array keys are pluralized element names (`candidates`, `fingerprints`, `parameters`, `rtcp-fbs`, `sources`, `web-sockets`) (lines 42-73).

## In the system

Zero consumers anywhere in the ported stack (grep 2026-10-22); superseded by the colibri2 Kotlin pair. Dead code.

## Behavior notes

1. Source compaction rule: a source with no `name`, no `rid`, and no parameters serializes as the bare SSRC number, not an object (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:403-433).
2. Transport serialization injects an `xmlns` key when an explicit namespace is set (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:79, 526-553).

## Rust design

Drop. Dead code with a live successor (see links). Fact 1's bare-SSRC compaction is worth remembering if the colibri2 JSON source form is ever revised — but the live colibri2 serializer has its own rules, already recorded.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None to port.

## Open questions

none.
