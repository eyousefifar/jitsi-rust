---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java
lang: java
loc: 145
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-003]
touchpoints: ["relay@jitsi:colibri2", "conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<relay>` element: one bridge-to-bridge (Octo/cascade) link inside `conference-modify` (docs/04-protocol-reference.md#4, `<relay>` row). It is an `AbstractConferenceEntity`, so it shares `id`/`create`/`expire` and the media/transport/sources slots, and adds `mesh-id` plus a remote `Endpoints` list.

## In the system

The focus creates relays in `Colibri2Session.createRelay` and transports them in `setTransport` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:346-375, 530-611). The bridge handles them in `Colibri2ConferenceHandler.handleColibri2Relay`, reading `meshId` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:420-440). Parsed through its `Provider` (Colibri2Relay.java:135-144), registered by `IqProviderUtils` (IqProviderUtils.java:153-154).

## Behavior notes

1. Element `relay`, namespace `jitsi:colibri2` (Colibri2Relay.java:28-33).
2. Attribute `mesh-id`, omitted when null (Colibri2Relay.java:38, 55-58).
3. Optional child `Endpoints` holding the remote endpoints seen over the relay (Colibri2Relay.java:60-63, 77-80); the element class is [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]].
4. Entity inheritance: `id` required, `create`/`expire` default false and omitted, plus `Media`/`Transport`/`Sources` children from the base builder (Colibri2Relay.java:23-24, 51-53; AbstractConferenceEntity.java:72-106).
5. The provider adds no validation beyond the base id check (Colibri2Relay.java:135-144; AbstractConferenceEntity.java:254-258).
6. The XML model allows several relays per IQ; docs/04-protocol-reference.md:72 states the deployment convention is at most one per IQ. jicofo sends them one per request in practice (Colibri2Session.kt:346-375). The port should accept multiple without special-casing.

## Rust design

`pub struct Colibri2Relay { common: EntityCommon, mesh_id: Option<String>, endpoints: Option<Endpoints> }` next to the endpoint model in `crates/protocol::colibri2`. Same serde attributes as the endpoint (omit-when-none, defaults for booleans). No relay-specific enum needed; it is a plain struct. Relay semantics (ICE roles, DTLS direction, websocket side selection) live in the bridge and focus crates, not here.

## Performance opportunities

none applies. Relays appear at most once per conference modify in practice; nothing on this path repeats enough to matter (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated test. Fixtures: a relay create with `mesh-id`, media, and transport; a relay with `Endpoints` child; a relay expire. Round-trip each (R-pr-002). The jicofo relay signaling tests cover the write side ([[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt]]).

## Open questions

1. Whether the bridge ever reads the relay's `Sources`/`Media` children or only `mesh-id` and transport. The handler grep shows `meshId`; confirm the rest when porting `handleColibri2Relay` (Colibri2ConferenceHandler.kt:420-440). resolved: handleColibri2Relay reads only id, meshId, transport.iceControlling, transport.useUniquePort and transport.sctp (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:420-446); the relay's Sources/Media children are never read
