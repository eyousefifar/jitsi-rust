---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesPacketExtension.java
lang: java
loc: 91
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesProvider.java]]"
---
## Purpose

COIN `languages` element: one `stringvalues` child holding a space-separated language list (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesPacketExtension.java:38-43). Dead package.

## In the system

Parsed by `UserLanguagesProvider`. No consumer in the ported stack.

## Behavior notes

1. Element `languages`, namespace `urn:ietf:params:xml:ns:conference-info`; child element is `stringvalues` despite the constant prefix `ELEMENT_LANGUAGES` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserLanguagesPacketExtension.java:33-43, 83-90).
1. Structure (citation-gate pass, grep-verified): the file declares `UserLanguagesPacketExtension` (UserLanguagesPacketExtension.java:27).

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
