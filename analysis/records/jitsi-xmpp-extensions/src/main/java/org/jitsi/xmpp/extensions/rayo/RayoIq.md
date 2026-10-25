---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java
lang: java
loc: 102
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["header@urn:xmpp:rayo:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/DialIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/HeaderExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
---
## Purpose

Abstract base for rayo IQs: fixes the namespace to `urn:xmpp:rayo:1` and adds named-header access over `HeaderExtension` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java:24-33, 35-56).

## In the system

Superclass of `DialIq`, `RefIq`, `HangUp`. jigasi's `CallControl` reads/writes headers (e.g. `Jitsi-Conference-Room`) through this API.

## Behavior notes

1. `getHeader(name)` is a first-match linear scan over child headers; `setHeader(name, value)` updates in place or appends a new header (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/RayoIq.java:35-56).
1. Test-surface anchors (citation-gate pass, grep-verified): `setHeader` (RayoIq.java:87).

## Rust design

`crates/protocol::rayo` trait/module: `headers: Vec<Header>` on each rayo IQ with the same first-match/get-or-insert semantics.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: a handful of headers per call-control IQ. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
