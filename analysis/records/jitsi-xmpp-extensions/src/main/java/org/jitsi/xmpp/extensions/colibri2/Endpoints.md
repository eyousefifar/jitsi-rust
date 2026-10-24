---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java
lang: java
loc: 98
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-modify@jitsi:colibri2", "relay@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/relay-create"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<endpoints>` wrapper element (namespace `jitsi:colibri2`). It is an insertion-ordered list of `<endpoint>` ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]) children. Its only wire location is inside a `<relay>`.

## In the system

Registered for parsing with a generic `DefaultPacketExtensionProvider` (jitsi-xmpp-extensions:.../IqProviderUtils.java:156-157). Built only by the focus relay paths: `Endpoints.getBuilder()` feeds `relay.setEndpoints` in relay update, expire, and create (jicofo:.../Colibri2Session.kt:629, 643, 687). [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]] holds at most one `Endpoints` child (Colibri2Relay.java:77-79, 104, 116).

## Behavior notes

1. Element `endpoints`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../Endpoints.java:27-37).
2. The builder keeps endpoint order; `getEndpoints` filters children by type (Endpoints.java:54-57, 63-66).
3. Top-level endpoints are NOT wrapped: `conference-modify` attaches `<endpoint>` elements directly as IQ extensions (jitsi-xmpp-extensions:.../AbstractConferenceModificationIQ.java:38-49, 87-90). The bridge iterates that flat list (`iq.endpoints`, Colibri2ConferenceHandler.kt:566-593). Wire placement matters: `<endpoints>` is relay-only.
4. Validity rules over endpoint batches (no mixing with relays; batch endpoints must carry only expire or force-mute) are enforced by the bridge handler, not by this container (Colibri2ConferenceHandler.kt:566-581).

## Rust design

`decision: replace`. A `struct Endpoints { endpoints: Vec<Endpoint> }` in `crates/protocol`. Serialize as `<endpoints>` only in the relay context; `Endpoint` serializes bare at the IQ level. Preserve child order — relay endpoint creates are order-sensitive for the handler's `addEndpoints` batching (Colibri2ConferenceHandler.kt:494-524).

## Performance opportunities

None applies. The container allocates one Vec per relay modify. That is per-control-message work on the focus side, never per-packet (docs/10-performance-playbook.md#5 items 1-5 all bounded and trivial here).

## Tests and fixtures

Round-trip coverage comes with `src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` (worklist item). Fixture `colibri2/relay-create`: a relay create IQ carrying `<endpoints>` with one create and one expire endpoint.

## Open questions

1. Whether `DefaultPacketExtensionProvider` would retain unknown child types inside `<endpoints>` on parse (relevant to R-pr-003 round-trips). Resolve by reading DefaultPacketExtensionProvider when writing the shared-provider note; currently unverified. resolved: answered by reading DefaultPacketExtensionProvider: an unregistered child (element,namespace) is logged and SKIPPED, not retained (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java:127-136); unknown children inside <endpoints> are dropped on parse — the Rust port may retain them instead for R-pr-003, a deliberate loosening to note in review
