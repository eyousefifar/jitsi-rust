---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java
lang: java
loc: 161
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumProvider.java]]"
---
## Purpose

COIN `medium` element: `label` attribute plus optional `display-text`, `type`, `status` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java:38-58). Dead package.

## In the system

Constructed by `ConferenceMediumProvider` with a hard-coded element name `entry` — the class constant `ELEMENT=medium` is used only as the end-tag sentinel (see provider). No consumer in the ported stack.

## Behavior notes

1. Element name is a constructor parameter; the provider always passes `entry`, while `ELEMENT = "medium"` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java:38, 81-85; ConferenceMediumProvider.java:64-65) — an upstream name mismatch.
2. Child serialization order: `display-text`, `type`, `status`, all omitted when null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ConferenceMediumPacketExtension.java:150-160).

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
