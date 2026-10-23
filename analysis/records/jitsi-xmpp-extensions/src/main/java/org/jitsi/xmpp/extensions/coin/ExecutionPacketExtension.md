---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ExecutionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/ExecutionPacketExtension.java
lang: java
loc: 171
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["joining-info@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java]]"
---
## Purpose

COIN execution-info element with a parameterized element name (`referred`, `disconnection-info`, `joining-info`, `modified`) and children `by`, `display-text` (as "when"), `reason` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ExecutionPacketExtension.java:38-69). Dead package.

## In the system

No provider parses it and no consumer constructs it anywhere in the clone — constructed by nothing outside the class itself. Dead even within the dead package.

## Behavior notes

1. `NAMESPACE` is `null`; element name is a constructor parameter (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ExecutionPacketExtension.java:33, 148-152).
2. Serialization order: `by`, `display-text`, `reason` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ExecutionPacketExtension.java:159-168).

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
