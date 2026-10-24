---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java
lang: java
loc: 110
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["conference-modified@jitsi:colibri2", "endpoint@jitsi:colibri2", "relay@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The result IQ of the Colibri2 exchange: `<conference-modified>`. The bridge answers every `conference-modify` with it, echoing one entity per request entity and optionally adding the conference-level feedback `Sources` (docs/04-protocol-reference.md#4, item 7 of docs/02-media-plane.md#8).

## In the system

Built by the bridge in `Colibri2ConferenceHandler.doHandleConferenceModifyIQ` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:85-110). Consumed by the focus in `ColibriV2SessionManager.handleResponse` and `Extensions.kt` `parseTransport`/`parseSources` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt:722-845; Extensions.kt:36-58). Parsed by [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQProvider.java]].

## Behavior notes

1. Element `conference-modified`, namespace `jitsi:colibri2` (ConferenceModifiedIQ.java:28, and the base NAMESPACE at AbstractConferenceModificationIQ.java:30).
2. The child element itself is empty (`setEmptyElement`); all payload rides as stanza extensions (ConferenceModifiedIQ.java:41-48).
3. Payload: the inherited endpoint/relay list, in the order the bridge adds them, plus one optional `Sources` extension (ConferenceModifiedIQ.java:31-39, 53-56; AbstractConferenceModificationIQ.java:34-42).
4. The bridge adds feedback sources when the request created the conference or any endpoint (Colibri2ConferenceHandler.kt:115-119). The focus reads them under owner "jvb" (Extensions.kt:39-58).
5. Response entities mirror request entities: one response endpoint per request endpoint and one response relay per request relay (Colibri2ConferenceHandler.kt:88-90, 95-112; addRelay at 112). A response entity is the bridge's view of the accepted state, so consumers diff request against response (unverified beyond the handler code; the diff logic lives in jicofo's manager).
6. Builder overloads take `IqData` (used by the provider during parse), a connection, or a stanza id (ConferenceModifiedIQ.java:59-74).

## Rust design

`pub struct ConferenceModified { entities: Vec<ConferenceEntity>, sources: Option<Sources> }` in `crates/protocol::colibri2`, sharing the `ConferenceEntity` enum with the request type (see the AbstractConferenceModificationIQ record). The stanza envelope (type `result`, id echo) is produced by the XMPP crate layer, not by this model. Serialization order: entities in vector order, then sources, matching the builder add order of facts 3-4 so fixtures round-trip byte-comparably.

## Performance opportunities

none applies. One IQ per control exchange; the entity list dominates cost and is covered by the entity record (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated test. Fixtures: a create-response with feedback sources (`jvb-a0`/`jvb-v0` ids per docs/04-protocol-reference.md:76), an update-response without sources, and a response echoing an expired endpoint. Round-trip each (R-pr-002). Focus-side consumption is exercised by [[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt]].

## Open questions

1. Whether the response ever carries extensions other than endpoints, relays, and sources (for example transport on an ICE-restart response rides inside the endpoint entity). Confirm while porting the response handler; current evidence says entities plus sources only (ConferenceModifiedIQ.java:31-39, 53-56). resolved: transport on an ICE-restart response rides inside the endpoint entity (the handler decides whether the response endpoint carries a transport: Colibri2ConferenceHandler.kt:190-204, 317-359); no other extension types are evidenced
