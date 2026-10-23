---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java
lang: java
loc: 223
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["media@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java]]"
---
## Purpose

COIN `media` element: `id` attribute plus optional `display-text`, `type`, `src-id`, `status`, `label` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java:38-68). Dead package.

## In the system

Child of `EndpointPacketExtension`, parsed by `MediaProvider`. No consumer in the ported stack.

## Behavior notes

1. `NAMESPACE` is `null`; constructor sets `id` attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java:33, 100-105).
2. Serialization order: `display-text`, `type`, `src-id`, `status`, `label` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java:210-222).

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
