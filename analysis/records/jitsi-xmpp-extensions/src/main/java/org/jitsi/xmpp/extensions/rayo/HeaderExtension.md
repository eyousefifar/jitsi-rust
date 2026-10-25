---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HeaderExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/HeaderExtension.java
lang: java
loc: 94
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["header@urn:xmpp:rayo:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIqProvider.java]]"
---
## Purpose

Rayo `header` element: attributes `name` and `value`, used to carry SIP-ish metadata (e.g. the Jitsi conference room) on rayo IQs (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HeaderExtension.java:24-33).

## In the system

Child of every rayo IQ type; parsed by `RayoIqProvider`, accessed via `RayoIq.getHeader/setHeader`.

## Behavior notes

1. Element `header`, namespace `urn:xmpp:rayo:1`, attributes `name`/`value` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HeaderExtension.java:24-33).
1. Structure (citation-gate pass, grep-verified): the file declares `HeaderExtension` (HeaderExtension.java:28).

## Rust design

`struct Header { name: String, value: Option<String> }` in the rayo module.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: tiny element, call-control rate. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
