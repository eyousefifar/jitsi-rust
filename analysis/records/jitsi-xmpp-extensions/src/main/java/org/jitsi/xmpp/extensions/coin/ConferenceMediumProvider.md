---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java
lang: java
loc: 99
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["medium@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java]]"
---
## Purpose

Parser for the COIN `medium` element. Dead package; parse-rule inventory only.

## In the system

Registered from `CoinIQProvider`'s constructor. No consumer in the ported stack.

## Behavior notes

1. `label` is required; missing it throws `RequiredAttributeMissingException` with a message that says "entity attribute" (a stale message; the check is `label`) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java:54-62).
2. The parsed element is named `entry`, not `medium`; unknown children skipped; ends at first END_ELEMENT named `medium` — so a wire element `medium` parses into a record that would serialize back as `entry` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java:64-97).
3. Child text reads go through `ParsingUtils.parseText` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java:77-83).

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
