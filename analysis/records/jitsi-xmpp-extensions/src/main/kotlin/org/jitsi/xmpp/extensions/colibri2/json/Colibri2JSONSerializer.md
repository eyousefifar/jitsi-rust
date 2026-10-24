---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt
lang: kt
loc: 294
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [serde, serde_json]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt"]
fixtures_needed: ["colibri2/json/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java]]"
---
## Purpose

JSON serialization of the colibri2 `conference-modify` and `conference-modified` IQs. It is the schema definition for the HTTP/JSON form of colibri2 used by the bridge's REST API (`POST`/`PATCH /colibri/v2/conferences`, jitsi-videobridge:doc/rest-colibri2.md:7, 40-44). The class constants at Colibri2JSONSerializer.kt:50-92 are the wire-visible JSON key names the `protocol` crate must reproduce exactly.

Scope correction: this is not the client bridge-channel encoding. The WebSocket bridge channel uses a separate typed message set keyed by `colibriClass` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt:20-61; docs/04-protocol-reference.md#6, docs/04-protocol-reference.md:99). Nothing in jicofo or jvb feeds this class over a WebSocket; its only main-tree consumer is the REST layer.

## In the system

`Conferences.java` calls `serializeConferenceModified` on the bridge's `conference-modified` result and returns it as the REST response body (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java:176-186). The deserializer sibling builds the same IQ model from JSON ([[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]). Payload types, header extensions, SSRC sources, and ICE-UDP transport bodies are delegated to the colibri v1 helpers (Colibri2JSONSerializer.kt:97, 100, 118, 130, 132; jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java).

## Behavior notes

1. See Purpose; the P2 analysis pass captured the contract without deep behavior facts. Marked `unverified` pending the port pass.

## Rust design

One serde model in `crates/protocol`, shared with the deserializer and the XML model: `ConferenceModifyJson`/`ConferenceModifiedJson` mirror the IQ; `EndpointJson`, `RelayJson`, `MediaJson`, `MediaSourceJson`, `TransportJson`, `SctpJson`, `ForceMuteJson`, `InitialLastNJson`, `ConnectJson` mirror facts 2-9. Use `#[serde(skip_serializing_if)]` for every default-omitted field (facts 2-4, 7-8) and plain fields for the always-written ones (meeting-id, media type, force-mute booleans). Keep `serde` as the schema source and `serde_json` as the encoder; key order is not significant because the upstream golden test compares JSON semantically (`shouldEqualJson`, Colibri2JSONSerializerTest.kt:56-58). Serialize the XML side separately with quick-xml from the same IQ model; do not model JSON as the canonical form.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one JSON tree per response; Jackson builds an ObjectNode tree then stringifies (Conferences.java:180-186). In Rust, `serde_json::to_string` writes straight to a string. 2. Copies: one. 3. Locks: none. 4. Syscalls: none (HTTP layer owns I/O). 5. At 10x scale: REST conference creates are per-conference control events, orders of magnitude below the packet path; nothing breaks first. 6. Technique: docs/10 S6 (simd-json) does not apply — S6 scopes itself to the fixed `colibriClass` bridge-channel set (docs/10-performance-playbook.md#2, S6), which is a different format. S9 (permessage-deflate) is a transport-layer concern, not this file.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize straight to `String` with serde instead of building an intermediate JSON tree | One tree allocation per response removed | low | Checklist item 1: the response is written once; a tree is pure intermediate state |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt` wholesale. Its model is ideal for the port: a golden `Mapping(name, xml, json, clazz)` table (Colibri2JSONSerializerTest.kt:105+) run in both directions — parse the XML IQ, serialize, compare JSON semantically (Colibri2JSONSerializerTest.kt:41-58); deserialize the JSON, rebuild XML, require byte-identical XML via `checkForIdentical` (60-98). Port it as Rust golden fixtures under `colibri2/json/`: one `(xml, json)` pair per mapping. This fixture set gates risk: medium (docs/11 section 3.1 rule 4).

## Open questions

1. The full mapping list in the test was not read line by line in this pass; enumerate every `Mapping` entry when building the fixtures to guarantee complete key coverage. Resolves by reading Colibri2JSONSerializerTest.kt:105-727 once, during fixture creation. resolved: the test carries 11 Mapping entries (grep count over jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt); the colibri2/json/ fixture pass enumerates them into the golden set
2. Whether any external tooling (jibri, jigasi) also consumes this JSON shape. Resolve by grepping those repos when their analysis starts; today only jvb REST is verified. resolved: grep over jibri and jigasi main trees finds no colibri2 JSON consumer; only the jvb REST layer is verified
