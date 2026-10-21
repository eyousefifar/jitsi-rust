---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt
lang: kt
loc: 48
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["initial-last-n@jitsi:colibri2", "conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

The colibri2 `<initial-last-n>` element: one integer attribute that tells the bridge the initial Last-N value for an endpoint at create or update time. It is a child of `<endpoint>` (docs/04-protocol-reference.md#4, docs/04-protocol-reference.md:69).

## In the system

Focus side: a client puts the element inside the video content of its jingle session-accept/transport-accept; the focus extracts it from the video content only (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:455-456), threads it through `acceptSession` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1526-1546), and sets it on the endpoint in `updateParticipant`; the update is a no-op when transport, sources, and initialLastN are all null (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:167-200).

Bridge side: the provider is registered for element `initial-last-n` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:178); `Colibri2Endpoint` carries it (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java:143-145, 270-276); the handler copies it onto the endpoint (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:273-274) and `Endpoint.setInitialLastN` applies it once (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1172-1177).

## Behavior notes

1. Element `initial-last-n`, namespace `jitsi:colibri2`, single attribute `value` (InitialLastN.kt:31-33).
2. Parse rules: a missing `value` throws `RequiredAttributeMissingException`; a non-integer throws `SmackParsingException` (InitialLastN.kt:39-47). Any `Int` is accepted, including negatives.
3. The provider extends `ExtensionElementProvider` and parses no children (InitialLastN.kt:37-39).
4. Bridge application is one-shot and transport-gated: if the endpoint's message transport is already connected the value is ignored with a log; otherwise it is set as `bitrateController.lastN` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1172-1177). Later Last-N changes flow through the bridge channel, not this element (docs/02-media-plane.md#7 catalog).
5. JSON form: an object `{"value": N}` under key `initial-last-n` (Colibri2JSONSerializer.kt:171-173, 185; Colibri2JSONDeserializer.kt:189-192 requires a number, else `IllegalArgumentException`).

## Rust design

`pub struct InitialLastN { pub value: i32 }` in `crates/protocol`, with `quick-xml` parse/serialize for the attribute and a serde struct `{ "value": i32 }` for the JSON mirror. Keep `i32` to preserve upstream's `Int` width (fact 2); do not clamp to `u32`. Parse errors map to the two rejection cases (missing, non-integer). The one-shot transport-gated application lives in the bridge crate, not here; port fact 4's guard when implementing `Endpoint`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: none; one integer. 2. Copies: none. 3. Locks: none. 4. Syscalls: none. 5. At 10x scale: one element per endpoint in an IQ; negligible. 6. Technique: none applies.

None applies. The file is a single-attribute value type on the control plane.

## Tests and fixtures

No dedicated upstream test. Covered indirectly by the JSON round-trip suite ([[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt]], sample with `initial-last-n value='13'` at Colibri2JSONSerializerTest.kt:104-129) and the jvb handler suite. Fixture needed (`colibri2/`): an endpoint with `initial-last-n` round-tripped through XML and JSON, plus a negative value case (R-pr-002).

## Open questions

none.
