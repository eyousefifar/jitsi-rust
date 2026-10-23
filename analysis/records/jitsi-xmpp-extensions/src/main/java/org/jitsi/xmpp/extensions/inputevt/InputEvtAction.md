---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtAction.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtAction.java
lang: java
loc: 89
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["inputevt@http://jitsi.org/protocol/inputevt"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQ.java]]"
---
## Purpose

Enum `notify`, `start`, `stop` for the inputevt `action` attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtAction.java:20-30). Dead package.

## In the system

Used only by `InputEvtIQ`/`InputEvtIQProvider`. No consumer in the ported stack.

## Behavior notes

1. `parseString` throws `IllegalArgumentException` on unknown text (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtAction.java:42-50).

## Rust design

Drop. Dead wire surface (see [InputEvtIQ.md](InputEvtIQ.md)); no Rust code.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | P2 auxiliary file: no per-packet or per-request hot path here; control-plane work is bounded by the join/update gates already covered upstream. |

## Tests and fixtures

None to port.

## Open questions

none.
