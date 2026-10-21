---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java
lang: java
loc: 107
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---

## Purpose

Base class of both Colibri2 IQs, `conference-modify` (request) and `conference-modified` (result). It fixes the namespace `jitsi:colibri2` and carries the ordered list of conference entities (`<endpoint>`, `<relay>`) as child extensions. This is the wire frame of docs/04-protocol-reference.md#4.

## In the system

`ConferenceModifyIQ` and `ConferenceModifiedIQ` extend it (ConferenceModifyIQ.java:23-24, ConferenceModifiedIQ.java:22-24). The focus builds requests through this builder in [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]] (Colibri2Session.kt:126-164). The bridge walks the list in `Colibri2ConferenceHandler.doHandleConferenceModifyIQ` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:87-110) and echoes one response entity per request entity.

## Behavior notes

1. `NAMESPACE = "jitsi:colibri2"` (AbstractConferenceModificationIQ.java:30).
2. The builder collects `AbstractConferenceEntity` items in call order and the constructor adds them as stanza extensions in that order (AbstractConferenceModificationIQ.java:34-42, 63, 80-95).
3. `getEndpoints()` and `getRelays()` re-filter the extension list by Java class, so a mixed endpoint/relay sequence is returned as two lists while the wire keeps one ordered sequence (AbstractConferenceModificationIQ.java:47-58).
4. The builder is the Smack generic self-type pattern (`Builder<I>`) with `addEndpoint` and `addRelay` as thin wrappers over `addConferenceEntity` (AbstractConferenceModificationIQ.java:60-106).
5. No attributes of its own beyond the Smack IQ envelope (`type`, `id`, `from`, `to`); both concrete IQs write their attributes on the empty child element (ConferenceModifyIQ.java:113-140).

## Rust design

In `crates/protocol`, one enum `ConferenceEntity { Endpoint(Endpoint), Relay(Relay) }` in a `Vec<ConferenceEntity>` on both `ConferenceModify` and `ConferenceModified` payloads. The enum preserves wire order, which fact 3's typed lists only recover by filtering; this is a faithful equivalent, not a change. Serialization emits `to`/`from`/`type`/`id` from the stanza envelope, then the children in vector order. No async, no locks; plain value types.

## Performance opportunities

none applies. The class is a plain ordered container; per-message cost is dominated by stanza transport, not by this list (docs/10-performance-playbook.md#5, checklist 1-6).

## Tests and fixtures

No dedicated test; covered indirectly by [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]], [[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt]], and the jicofo session tests. Fixture need: a `conference-modify` with an endpoint and a relay in one IQ, round-tripped to prove order preservation (R-pr-002).

## Open questions

none.
