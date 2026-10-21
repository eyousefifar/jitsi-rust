---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java
lang: java
loc: 70
kind: source
priority: 1
target: protocol
subsystem: protocol.message
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["json-message@http://jitsi.org/jitmeet"]
rust_crates: [quick-xml, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/json-message.xml"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
---

## Purpose

The `json-message` envelope for application JSON on message stanzas (docs/04-protocol-reference.md#5). The element is `json-message` in namespace `http://jitsi.org/jitmeet`; the payload is opaque text (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java:34, 55-69).

## In the system

The class defines only the envelope; every consumer owns its own JSON schema. Consumers in jicofo: AV moderation (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt:61-63), room metadata (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt:50, 79-80; tests also set a `room` attribute on the element), and compact source signaling on Jingle IQs (`{"sources":...}`, jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:406-410). Consumers in jigasi: JvbConference.java:2656, 2863 and AudioModeration.java:633-634. The client peers are [[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]] and [[lib-jitsi-meet:modules/xmpp/AVModeration.ts]].

## Behavior notes

1. The JSON body is the text slot of `AbstractPacketExtension`; the constructor copies it in (`setText`, JsonMessageExtension.java:55-60).
2. Text is XML-escaped on write and unescaped on parse by the base class (org.jitsi.xmpp.extensions.AbstractPacketExtension.java:206-209); the JSON string itself is never validated (unverified: no schema check exists in this file).
3. Consumers may attach extra attributes (the `room` attribute appears in the jicofo RoomMetadataHandlerTest, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt:55). The Rust model must keep an attribute map, not fixed fields.

## Rust design

`struct JsonMessage { text: String, attributes: Vec<(String, String)> }` in `crates/protocol`. Keep the payload an opaque `String`; do not model inner JSON in the protocol crate. Each consumer (`crates/focus` RoomMetadata, AV moderation, source signaling) parses its own typed struct with `serde_json`, which matches the upstream split. Preserve unknown attributes for round-trip (R-pr-002, fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies at the envelope layer | - | - | Checklist items 1-2: one XML escape pass is inherent. The JSON parse cost is a consumer choice; docs/10 S6 (typed decode) applies to the colibri channel, not to this XML envelope. Source signaling JSON (JingleSession.kt:409) rides Jingle IQs, one per source update, not per packet. |

## Tests and fixtures

No upstream test for the class. Fixture `analysis/fixtures/xmpp/json-message.xml`: one message with JSON containing quotes and `<`, one with a `room` attribute, one empty element. Round-trip proves the escape rule (fact 2, R-pr-002).

## Open questions

Which senders set which extra attributes on `json-message` across clients? Resolve by grepping lib-jitsi-meet senders when porting the `crates/xmpp` message path (unverified beyond `room`).
