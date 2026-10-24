---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt
lang: kt
loc: 431
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [serde, serde_json]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt"]
fixtures_needed: ["colibri2/json/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java]]"
---
## Purpose

JSON deserialization into the colibri2 IQ builders: `deserializeConferenceModify` turns a REST request body into a `ConferenceModifyIQ`, `deserializeConferenceModified` into a `ConferenceModifiedIQ`. It is the input side of the bridge's colibri-over-REST API (jitsi-videobridge:doc/rest-colibri2.md:7, 40-44). Every field is type-checked at read time with Jackson `require` calls; violations throw `IllegalArgumentException`.

## In the system

`Conferences.java` parses the `POST /colibri/v2/conferences` body and feeds the built IQ to the normal bridge handler (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java:90-119); the `PATCH` variant does the same and pins the meeting-id from the path (Conferences.java:140-164). Both wrap any parse exception into HTTP 400 with the exception message (Conferences.java:108-112, 160-164). The serializer sibling ([[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]) owns the key names. Nested payload types, header extensions, sources, and ICE-UDP transport bodies reuse the colibri v1 helpers (Colibri2JSONDeserializer.kt:53, 58, 100, 127, 132; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java).

## Behavior notes

1. Validation style: every optional key is checked with `require(node.isX)` and fails with a message naming the key and the seen node type (example, Colibri2JSONDeserializer.kt:47, 52, 57). All failures surface as `IllegalArgumentException`, converted to HTTP 400 by the REST layer (Conferences.java:108-112).
2. Endpoint object: `id`, `create`, `expire`, `medias` array, `transport` object, `sources` array (Colibri2JSONDeserializer.kt:150-187); then `stats-id`, `muc-role` (parsed with `MUCRole.fromString`, invalid values throw), `force-mute`, `initial-last-n`, and `capabilities` (array of strings) (Colibri2JSONDeserializer.kt:211-247).
3. Relay object: entity base plus `mesh-id` and an `endpoints` array of nested endpoint objects (Colibri2JSONDeserializer.kt:249-265).
4. Force-mute: `audio`/`video` optional booleans, defaulting to false (Colibri2JSONDeserializer.kt:194-209). Initial-last-n: `value` must be a number or the call throws (189-192).
5. Media/media-source/transport/sctp bodies mirror the serializer's shape with the same per-key type checks (Colibri2JSONDeserializer.kt:45-134). Unlike the XML provider, the JSON layer sets `extmap-allow-mixed` from presence alone; the boolean value is checked but otherwise ignored (60-66).
6. Conference-modify: `meeting-id`, `name`, `create`, `expire`, `rtcstats-enabled` as typed keys (Colibri2JSONDeserializer.kt:302-333); `connects` is an array (335-419). Conference-modified: entity base plus a `sources` array (422-431). The returned builder starts with a placeholder IQ id (`builder("id")`, 299, 424); the REST caller never sees it.
7. Connect objects: `id`, `url`, `protocol`, `type` are read with `!!` and `valueOf(uppercase)` (Colibri2JSONDeserializer.kt:340-353). A missing key or an unknown enum value throws (NPE or `IllegalArgumentException`); unlike the XML provider there is no ws/wss scheme check and no URI-scheme validation at all (`URI(text)` accepts any scheme, 342). The XML-level header-name regex and CR/LF sanitization are also absent on this path (355-364 stores raw values).
8. Quirk to preserve: a `ping` object with only one of `interval`/`timeout` is silently dropped — the ping is set only when both parse as numbers (Colibri2JSONDeserializer.kt:367-386).
9. An empty `connects` array is preserved as "explicitly no connects" via `setEmptyConnects`, distinct from an absent key (Colibri2JSONDeserializer.kt:416-419; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java:233-235).
10. Unknown JSON keys are ignored throughout: the code reads only the keys it knows (whole file). Forward compatibility holds at the JSON layer too (R-pr-003).

## Rust design

Deserialize directly into the serde JSON structs shared with [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]], then convert into the canonical IQ model; do not add a second hand-written walker. Typed error enum (`MissingField(key)`, `WrongType { key, expected, got }`) replaces `require`; the REST layer maps every variant to 400 with the same message shape. Two deliberate deviations, each safe because they only reject what upstream silently accepts: (a) enforce the ws/wss scheme and header sanitization on the JSON path too, since the deserialized `Connect` reaches the same exporter code as the XML path (facts 7 vs Connect.kt:239-241, 285-292) — flag in review if byte-parity with the REST error contract is ever needed; (b) keep fact 8's both-or-nothing ping exactly, since it is observable. `muc-role` validation must accept Smack's value set (Colibri2JSONDeserializer.kt:221-226); mirror `MUCRole.fromString` and reject unknowns.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one tree per request (Jackson) plus one IQ model; Rust parses straight into the serde structs, removing the tree. 2. Copies: one (bytes to structs). 3. Locks: none. 4. Syscalls: none. 5. At 10x scale: REST conference creation is per-conference control traffic; the parse cost is negligible next to the IQ handling that follows. 6. Technique: docs/10 S6 does not apply — it names the `colibriClass` bridge-channel set (docs/10-performance-playbook.md#2, S6), a different format from this REST path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse into serde structs directly (no intermediate `ObjectNode` pass) | One full tree allocation per request removed | low | Checklist item 1: the request is consumed once; an intermediate tree is pure overhead |

## Tests and fixtures

Same suite as the serializer: [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt]] deserializes each golden JSON back to an IQ and requires byte-identical XML via `checkForIdentical` (Colibri2JSONSerializerTest.kt:60-98). Rust port: feed each `colibri2/json/` fixture to the deserializer, build the IQ XML, and diff against the fixture's XML. Add negative cases from this record: wrong node type per key (fact 1), connect with missing `id` (fact 7), single-key `ping` (fact 8), empty versus absent `connects` (fact 9). Fixtures gate risk: medium (docs/11 section 3.1 rule 4).

## Open questions

1. The REST layer catches `Exception` broadly (Conferences.java:108-112), so the exact upstream error surface for malformed bodies is any exception; confirm no non-IllegalArgumentException paths exist when porting (read the `!!` and `valueOf` sites). Resolves by a focused reread of Colibri2JSONDeserializer.kt:340-353 during implementation. resolved: verified by reread: every error path is require{} -> IllegalArgumentException (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt:336-356) plus Jackson parse exceptions; the REST layer catches Exception broadly, so the record's model holds
2. Whether the missing ws/wss check on the JSON path (fact 7) is deliberate upstream leniency or an oversight. Resolve by asking upstream or checking git history; until then keep the deviation flagged in review. blocked: deliberate-or-oversight needs an upstream product call or deeper git archaeology (the clone's history for this file shows only the synthetic-endpoint commit); keep the deviation flagged in review
