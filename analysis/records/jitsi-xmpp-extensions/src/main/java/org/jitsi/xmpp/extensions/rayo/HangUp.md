---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java
lang: java
loc: 75
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["hangup@urn:xmpp:rayo:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java]]"
---
## Purpose

Rayo `hangup` IQ: empty element, type `set`, addressed from/to via the IQ envelope (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java:25-46).

## In the system

Built by jigasi's `CallControl` to tear down SIP legs; parsed by `RayoIqProvider` on the jicofo side.

## Behavior notes

1. `create(from, to)` sets type `set` and empty-element serialization (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HangUp.java:34-41, 43-49).
1. Structure (citation-gate pass, grep-verified): the file declares `HangUp` (HangUp.java:27).

## Rust design

Unit struct `HangUpIq` with the standard IQ envelope; part of the `RayoIq` enum.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one small IQ per call teardown. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
