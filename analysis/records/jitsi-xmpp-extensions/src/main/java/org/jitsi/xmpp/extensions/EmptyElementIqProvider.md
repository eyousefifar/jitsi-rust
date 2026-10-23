---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java
lang: java
loc: 85
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["empty-element iq base"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/JingleInfoQueryIQProvider.java]]"
---
## Purpose

Base IQ provider for element-only IQs: verify `(element, namespace)`, construct the IQ, then skip to the matching end tag without reading children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:28-84). Subclassed by `JingleInfoQueryIQProvider` and the shutdown providers.

## In the system

Every subclass supplies `createInstance()` plus fixed element/namespace strings. Non-matching namespace or element returns null so Smack falls through to other providers (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:59-81).

## Behavior notes

1. Namespace equality is exact-string before element-name check; both must match or the provider returns null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:59-60).
2. The skip loop advances until the END_ELEMENT whose name equals the root element name; nested children with other names are skipped without inspection, and children matching the root name inside would end parsing early (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:66-76).
3. Parse safety comes from [SafeParseIqProvider.md](SafeParseIqProvider.md), which this class extends (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java:29).

## Rust design

One generic `parse_empty_element(input, element, namespace) -> Result<(), ParseError>` in `crates/protocol`; the IQ type is constructed by the caller on success. Fact 2's flat-skip is safe here because these IQs have no children on the wire; the Rust version should track depth to be robust.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: two string compares plus a token skip per IQ; these IQs arrive once per shutdown event, not per message. |

## Tests and fixtures

No upstream test file. The port's acceptance test: `GracefulShutdownIqProviderTest` vectors from [GracefulShutdownIqProvider.md](colibri/GracefulShutdownIqProvider.md). Fixture: one empty-element IQ XML (`xmpp/`).

## Open questions

none.
