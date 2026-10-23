---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIqProvider.java
lang: java
loc: 56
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/EmptyElementIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/GracefulShutdownIqProvider.java]]"
---
## Purpose

Provider for `force-shutdown` over `EmptyElementIqProvider`, self-registering (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIqProvider.java:28-49). Mirror of the graceful variant.

## In the system

See [ForcefulShutdownIQ.md](ForcefulShutdownIQ.md).

## Behavior notes

1. Same gate/skip contract as [GracefulShutdownIqProvider.md](GracefulShutdownIqProvider.md) fact 1, keyed on element `force-shutdown` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ForcefulShutdownIqProvider.java:34-40; EmptyElementIqProvider.java:59-84).

## Rust design

Shared with graceful: one parse function keyed on element name.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: rare lifecycle stanza. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
