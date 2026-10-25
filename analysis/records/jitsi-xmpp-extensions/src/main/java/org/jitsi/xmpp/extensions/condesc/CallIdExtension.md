---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/CallIdExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/condesc/CallIdExtension.java
lang: java
loc: 57
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["callid@http://jitsi.org/protocol/condesc"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java]]"
---
## Purpose

Text-only element `callid` in the condesc namespace; the call id is the element's text content (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/CallIdExtension.java:22-33). Dead package.

## In the system

No consumer in the ported stack.

## Behavior notes

1. Element `callid`, namespace `http://jitsi.org/protocol/condesc`, value carried as text, not an attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/CallIdExtension.java:24-33).
1. Structure (citation-gate pass, grep-verified): the file declares `CallIdExtension` (CallIdExtension.java:26).

## Rust design

Drop. Dead wire surface (see [ConferenceDescriptionExtension.md](ConferenceDescriptionExtension.md)); no Rust code.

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
