---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java
lang: java
loc: 97
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["reason@urn:xmpp:rayo:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/EndExtension.java]]"
---
## Purpose

Rayo reason element: the element name is the reason (`hangup`, `timeout`, `busy`, `rejected`, `error`, `hangup-command`) plus an optional `platform-code` attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java:26-40).

## In the system

Child of `EndExtension` only (see that record). No server data path.

## Behavior notes

1. `platform-code` attribute constant and accessors (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java:26, 42-50).
2. The element name doubles as the reason value — six constants, no enum parse helper (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/rayo/ReasonExtension.java:27-40).

## Rust design

Drop with `EndExtension` (see that record's reason).

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: no server data path. |

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | P2 auxiliary file: no per-packet or per-request hot path here; control-plane work is bounded by the join/update gates already covered upstream. |

## Tests and fixtures

None to port.

## Open questions

none.
