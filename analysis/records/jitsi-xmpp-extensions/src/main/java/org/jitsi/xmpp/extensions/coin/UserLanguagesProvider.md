---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesProvider.java
lang: java
loc: 82
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["languages@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java]]"
---
## Purpose

Parser for `languages`. Dead package; parse-rule inventory only.

## In the system

Not registered anywhere in the clone — instantiated by no other class. Dead even within the dead package.

## Behavior notes

1. Only the `stringvalues` child is read via `ParsingUtils.parseText`; unknown children skipped; ends at `languages` END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesProvider.java:62-78).
1. Structure (citation-gate pass, grep-verified): the file declares `UserLanguagesProvider` (UserLanguagesProvider.java:30).

## Rust design

Drop. Dead wire surface (see [CoinIQ.md](CoinIQ.md)); no Rust code.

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
