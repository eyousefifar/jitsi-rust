---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java
lang: java
loc: 102
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/ForceMuteTest.java"]
fixtures_needed: ["colibri2/force-mute-batch"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---

## Purpose

The `<force-mute>` element (namespace `jitsi:colibri2`). It tells the bridge not to accept audio and/or video from one endpoint, via the boolean `audio` and `video` attributes (jitsi-xmpp-extensions:.../ForceMute.java:23-25, 47-57).

## In the system

A child of `<endpoint>`: the [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]] builder adds it and `getForceMute` reads it back (Colibri2Endpoint.java:90-93, 135-138). The focus sends it on endpoint create when the participant starts muted (jicofo:.../Colibri2Session.kt:141) and batches later changes through `updateForceMute` (Colibri2Session.kt:238-249). The bridge applies it with `endpoint.updateForceMute(it.audio, it.video)` (Colibri2ConferenceHandler.kt:313-315). Its provider is registered at IqProviderUtils.java:177 (own `Provider` subclass, ForceMute.java:95-101).

## Behavior notes

1. Element `force-mute`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../ForceMute.java:32-37).
2. `audio` and `video` default to false. The constructor writes an attribute only when the value differs from the default, so a `<force-mute/>` element means "not force-muted" (ForceMute.java:52-81).
3. Getters apply the same default: absent attribute parses as false (ForceMute.java:83-93). `Boolean.parseBoolean` accepts any case of "true"; every other value is false.
4. Batch force-mute requests may carry many endpoints and may target unknown ids: the bridge allows multiple endpoints when none has create/media/transport/sources, and silently ignores unknown ids in that case (Colibri2ConferenceHandler.kt:566-597). These rules live in the handler; the element itself carries no validation.

## Rust design

`decision: replace`. `struct ForceMute { audio: bool, video: bool }` in `crates/protocol`, serialized with `skip_serializing_if` on both fields to match fact 2 exactly. Parsing treats any non-"true" (case-insensitive) value as false, matching `Boolean.parseBoolean`. The force-mute-only batch and unknown-id tolerance are bridge semantics — they belong to the handler port ([[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]] fact 6), not to this type.

## Performance opportunities

None applies. Two booleans per endpoint per modify; no hot path, no allocation concern (docs/10-performance-playbook.md#5 items 1-5 all trivially bounded).

## Tests and fixtures

Port `src/test/java/org/jitsi/xmpp/extensions/colibri2/ForceMuteTest.java` (worklist item). Fixture `colibri2/force-mute-batch`: a request with several `<endpoint>` elements carrying only `<force-mute>`, including one unknown id.

## Open questions

none
