---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayProvider.java
lang: java
loc: 87
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["relay@google:jingleinfo"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayPacketExtension.java]]"
---
## Purpose

Parser for `relay`. Dead package; parse-rule inventory only.

## In the system

Instantiated by `JingleInfoQueryIQProvider`. No consumer in the ported stack.

## Behavior notes

1. `server` children dispatch through the global provider table; `token` read via coin's `ParsingUtils.parseText` — a cross-package dependency from jingleinfo into coin (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayProvider.java:29-31, 55-63).
1. Structure (citation-gate pass, grep-verified): the file declares `RelayProvider` (RelayProvider.java:31).

## Rust design

Drop. Dead wire surface (see [JingleInfoQueryIQ.md](JingleInfoQueryIQ.md)); no Rust code.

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
