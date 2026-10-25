---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java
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
touchpoints: ["graceful-shutdown@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/shutdown-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriConferenceIQ.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]]"
---
## Purpose

Empty-element IQ `graceful-shutdown` in the colibri v1 namespace — the bridge's drain announcement (docs/04-protocol-reference.md, shutdown row) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java:24-39).

## In the system

Sent by jvb, observed in the bridge MUC by jicofo's `BridgeMucDetector` to stop scheduling new conferences on a draining bridge.

## Behavior notes

1. Element `graceful-shutdown`, namespace `http://jitsi.org/protocol/colibri`, serialized as an empty element with no attributes or children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIQ.java:27-39).
1. Structure (citation-gate pass, grep-verified): the file declares `GracefulShutdownIQ` (GracefulShutdownIQ.java:26).

## Rust design

Unit struct `GracefulShutdownIq` in `crates/protocol`; serializer emits `<graceful-shutdown xmlns=.../>`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one empty element per bridge lifecycle event. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
