---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/StatePacketExtension.java
lang: java
loc: 164
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-state@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StateProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java]]"
---
## Purpose

COIN `conference-state` element: `user-count`, `active`, `locked` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StatePacketExtension.java:38-53). Dead package.

## In the system

Child of `CoinIQ`, parsed by `StateProvider`. No consumer in the ported stack.

## Behavior notes

1. Internal state is ints with sentinels: `active`/`locked` default `-1` (unknown), `userCount` default `0` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StatePacketExtension.java:58-68).
2. Serialization: `user-count` only when non-zero, `active`/`locked` emitted as booleans (`>0`) only when not `-1` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StatePacketExtension.java:134-161) — a user count of 0 cannot be expressed on the wire.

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
