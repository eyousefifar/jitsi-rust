---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java
lang: java
loc: 168
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-description@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionProvider.java]]"
---
## Purpose

COIN `conference-description` element: optional `subject`, `display-text`, `free-text`, `maximum-user-count` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java:38-59). Dead package.

## In the system

Child of `CoinIQ`, parsed by `DescriptionProvider`. No consumer in the ported stack.

## Behavior notes

1. `NAMESPACE` is `null` — the element carries no namespace on the wire (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java:33).
2. Serialization order: `subject`, `display-text`, `free-text`, then `maximum-user-count` only when non-zero (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java:153-167).
3. `subject` defaults to `""`, so `optElement` still emits `<subject/>` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/DescriptionPacketExtension.java:64, 158).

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
