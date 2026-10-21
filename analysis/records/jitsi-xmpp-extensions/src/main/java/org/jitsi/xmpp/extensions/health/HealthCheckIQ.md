---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQProvider.java]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---

## Purpose

The health check IQ: a `get` IQ with an empty `<healthcheck/>` child in namespace `http://jitsi.org/protocol/healthcheck` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQ.java:31-37). The focus pings bridges with it; the bridge answers with an empty result or a 500 error (jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java:183-234).

## In the system

The focus side `JvbDoctor` constructs it and blocks on the response (jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java:183-189, 215, 234). The bridge side handles it in `Videobridge.healthCheckIqReceived` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:572). The provider is registered by both jicofo (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:91) and the bridge (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:73). Wire shape: docs/04-protocol-reference.md, `healthcheck IQ (http://jitsi.org/protocol/healthcheck)`.

## Behavior notes

1. Element `healthcheck`, namespace `http://jitsi.org/protocol/healthcheck` (jitsi-xmpp-extensions:.../HealthCheckIQ.java:31-37).
2. The child element is always empty: `getIQChildElementBuilder` calls `setEmptyElement()` and adds no attributes or children (HealthCheckIQ.java:47-53). So the whole wire payload is `<healthcheck xmlns='http://jitsi.org/protocol/healthcheck'/>`.
3. The IQ type is not fixed by this class; the sender chooses it. `JvbDoctor` sends type `get` (jicofo:.../JvbDoctor.java:186). The bridge's failure path answers with an error IQ, not a payload (jicofo:.../JvbDoctor.java:215-241 interprets it).
4. No attributes, no children, no parse-time state. The type carries no data at all (HealthCheckIQ.java:25-53).

## Rust design

In `crates/protocol`: a unit struct `HealthCheckIq` with constants `ELEMENT` and `NAMESPACE`. Serialize as the bare empty element (fact 2). Parse accepts only the empty form; unknown attributes or children inside the element must not fail the parse (R-pr-003, forward compatibility), but note upstream's `EmptyElementIqProvider` requires the exact element name and namespace ([[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/health/HealthCheckIQProvider.java]]).

## Performance opportunities

None applies. One fixed empty element per health probe, one probe per bridge per 10 s (docs/10-performance-playbook.md#5 items 1-5 trivially bounded; not a per-packet path).

## Tests and fixtures

No upstream unit test exists for this class in jitsi-xmpp-extensions (`src/test` has no health package; verified by directory listing). `decision: port` still holds: the model is trivial and the round trip is covered by the provider fixture. Fixture `xmpp/healthcheck-iq.xml`: a `get` IQ with the empty child and its empty `result` response, per JvbDoctor usage (jicofo:.../JvbDoctor.java:183-241).

## Open questions

none
