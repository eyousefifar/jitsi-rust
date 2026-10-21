---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt
lang: kt
loc: 32
kind: source
priority: 0
target: protocol
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["connects@jitsi:colibri2", "conference-modify@jitsi:colibri2"]
rust_crates: [quick-xml, serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
---

## Purpose

The colibri2 `<connects>` container: a bare child of `conference-modify` that holds zero or more `<connect>` elements ([[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]). It exists so Smack's extension model can attach the connect list to the IQ (docs/04-protocol-reference.md#4, docs/04-protocol-reference.md:70).

## In the system

`ConferenceModifyIQ` holds at most one `Connects` child and exposes it through `getConnects` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java:179-181); the builder has `setEmptyConnects` to record "explicitly no connects" (ConferenceModifyIQ.java:233-235). `ConnectsProvider` is registered for element `connects` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java:180); Smack's default provider machinery fills it with the registered `connect` children. The bridge reads it in the handler (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:98). The JSON layer serializes the container as an array under key `connects` (Colibri2JSONSerializer.kt:261-263, 280-282) and marks empty-versus-absent on deserialize (Colibri2JSONDeserializer.kt:335-419, comment at 417).

## Behavior notes

1. Element `connects`, namespace `jitsi:colibri2` (= `ConferenceModifyIQ.NAMESPACE`) (Connects.kt:27-28).
2. The class only aggregates children: `getConnects` filters typed children, `addConnect` appends (Connects.kt:23-24). No attributes.
3. `ConnectsProvider` is the default `DefaultPacketExtensionProvider`; there is no custom validation at this level (Connects.kt:32).
4. The presence of an empty `<connects/>` is meaningful: `setEmptyConnects` distinguishes it from an absent element, and the JSON deserializer restores that distinction with `setEmptyConnects` when the array is empty (ConferenceModifyIQ.java:233-235; Colibri2JSONDeserializer.kt:416-419).
5. The IQ permits at most one `connects` element: `Builder.addConnect` accumulates into the list and there is no replacing setter — only `setEmptyConnects` signals the empty form (ConferenceModifyIQ.java:233-243).

## Rust design

No dedicated type. `ConferenceModify` in `crates/protocol` carries `connects: Option<Vec<Connect>>`. `None` means the element is absent; `Some(vec![])` means an explicit empty `<connects/>` (fact 4). Serialize the element when `Some`, emit each `Connect` as a child. This removes the container class entirely without changing the wire. Parser: a `connects` start element inside `conference-modify` opens a loop that parses `connect` children until its end tag; unknown children inside are skipped (R-pr-003).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): 1. Allocations: one `Vec` per IQ. 2. Copies: none beyond the child connects. 3. Locks: none. 4. Syscalls: none. 5. At 10x scale: connect counts per IQ are small (jicofo signals deltas only, Colibri2Session.kt:312-344). 6. Technique: none applies; the file is a container with no data path of its own.

None applies. The container holds no behavior to optimize.

## Tests and fixtures

No dedicated upstream test. Coverage comes from [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQTest.kt]] (IQ-level) and the JSON round-trip suite [[jitsi-xmpp-extensions:src/test/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializerTest.kt]]. Fixture needed (`colibri2/`): a `conference-modify` with two connects, plus one with an explicit empty `<connects/>`, round-tripped (R-pr-002).

## Open questions

none.
