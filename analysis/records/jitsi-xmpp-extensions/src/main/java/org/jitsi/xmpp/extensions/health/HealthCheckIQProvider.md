---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQProvider.java
lang: java
loc: 54
kind: source
priority: 1
target: protocol
subsystem: protocol.health
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["healthcheck@http://jitsi.org/protocol/healthcheck"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/healthcheck-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
---

## Purpose

Smack `IqProvider` for `HealthCheckIQ` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQProvider.java:27-29). It is the parse half of the healthcheck IQ; the model class is its sibling.

## In the system

Both ends register it. jicofo calls `HealthCheckIQProvider.registerIQProvider()` during Smack setup (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:91). The bridge does the same (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:73). `JvbDoctor` then receives parsed `HealthCheckIQ` responses ([[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]).

## Behavior notes

1. `registerIQProvider` creates the provider and adds it to `ProviderManager` for element `healthcheck`, namespace `http://jitsi.org/protocol/healthcheck`, then returns it (jitsi-xmpp-extensions:.../HealthCheckIQProvider.java:33-42).
2. It extends `EmptyElementIqProvider<HealthCheckIQ>` and only supplies `createInstance` (HealthCheckIQProvider.java:28, 49-53). All parse logic is inherited.
3. The inherited parse requires the parser to sit on the exact element name and namespace, then builds the instance from the empty element ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java]]:51-60). Unverified: exact behavior when the element has children (the base class skips to the end tag).
4. The constructor is `protected`; construction from outside goes through `registerIQProvider` (HealthCheckIQProvider.java:44-47). The registration is process-global mutable state in Smack.

## Rust design

In `crates/protocol`, the healthcheck model parse and serialize live on `HealthCheckIq` itself ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java]] Rust design). No separate provider type is needed: the Rust XMPP stack dispatches by `(element, namespace)` to a parse function, so this file collapses into a registry entry, not a type. Keep the pair `(element, namespace)` in a static protocol-element table so tests can assert registration parity with upstream Smack.kt lists.

## Performance opportunities

None applies. One registration per process; one element parse per health probe every 10 s per bridge (docs/10-performance-playbook.md#5 items 1-5 trivially bounded).

## Tests and fixtures

No upstream unit test (the jitsi-xmpp-extensions test tree has no health package; verified by listing). Coverage comes from the fixture round trip: `xmpp/healthcheck-iq.xml` parses to the unit model and re-serializes byte-identical, per R-pr-002.

## Open questions

none
