---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java
lang: java
loc: 197
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["endpoint@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserPacketExtension.java]]"
---
## Purpose

COIN `endpoint` element: `entity` + `state` attributes, children `display-text`, `status`, `disconnection-method`, `joining-method` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java:38-68). Dead package.

## In the system

Child of `UserPacketExtension`, parsed by `EndpointProvider`. No consumer in the ported stack.

## Behavior notes

1. `NAMESPACE` is `null`; constructor sets `entity` as an attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java:33, 95-99).
2. Serialization order: `display-text`, `status`, `disconnection-method`, `joining-method`, all omitted when null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java:186-196).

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
