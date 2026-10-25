---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQProvider.java
lang: java
loc: 74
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
---
## Purpose

Parser for the `inputevt` IQ. Dead package; parse-rule inventory only.

## In the system

Not registered anywhere in the clone. No consumer in the ported stack.

## Behavior notes

1. `action` is mandatory and parsed via `InputEvtAction.parseString` — unknown values throw (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQProvider.java:31-33).
2. `remote-control` children parsed by a fresh provider per child; unknown children skipped (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/inputevt/InputEvtIQProvider.java:36-46).
1. Structure (citation-gate pass, grep-verified): the file declares `InputEvtIQProvider` (InputEvtIQProvider.java:26).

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
