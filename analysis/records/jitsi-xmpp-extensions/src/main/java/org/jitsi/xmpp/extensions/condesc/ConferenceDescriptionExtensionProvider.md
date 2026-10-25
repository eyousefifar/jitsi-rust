---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtensionProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtensionProvider.java
lang: java
loc: 96
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["conference@http://jitsi.org/protocol/condesc"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/TransportExtension.java]]"
---
## Purpose

Parser for the condesc `conference` element. Dead package; parse-rule inventory only.

## In the system

Not registered anywhere in the clone. No consumer in the ported stack.

## Behavior notes

1. All root attributes copied verbatim (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtensionProvider.java:28-34).
2. `transport` children capture only the element's namespace into a `TransportExtension`; other children ignored; ends at `conference` END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/condesc/ConferenceDescriptionExtensionProvider.java:40-62).
1. Structure (citation-gate pass, grep-verified): the file declares `ConferenceDescriptionExtensionProvider` (ConferenceDescriptionExtensionProvider.java:29).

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
