---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIQ.java
lang: java
loc: 54
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-xs-001]
touchpoints: ["force-shutdown@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/shutdown-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java]]"
---
## Purpose

Empty-element IQ `force-shutdown` in the colibri v1 namespace — immediate shutdown announcement (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIQ.java:24-39).

## In the system

Same flow as the graceful variant; jicofo marks the bridge dead on receipt.

## Behavior notes

1. Element `force-shutdown`, namespace `http://jitsi.org/protocol/colibri`, empty element serialization (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIQ.java:27-39).
1. Structure (citation-gate pass, grep-verified): the file declares `ForcefulShutdownIQ` (ForcefulShutdownIQ.java:26).

## Rust design

Unit struct alongside `GracefulShutdownIq`; shared serializer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: rare lifecycle stanza. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
