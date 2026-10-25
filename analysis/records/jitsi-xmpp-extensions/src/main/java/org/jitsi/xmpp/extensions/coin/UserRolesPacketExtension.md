---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserRolesPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/UserRolesPacketExtension.java
lang: java
loc: 96
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["roles@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java]]"
---
## Purpose

COIN `roles` element: one `entry` child per role string (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserRolesPacketExtension.java:40-45). Dead package.

## In the system

Registered via `DefaultPacketExtensionProvider` from `CoinIQProvider`; note `DefaultPacketExtensionProvider` never populates the roles list (it only sets attributes/text), so parsed roles are always empty — parse/write asymmetry. No consumer in the ported stack.

## Behavior notes

1. Element `roles`, namespace `urn:ietf:params:xml:ns:conference-info`; serialization emits one `<entry>role</entry>` per role (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserRolesPacketExtension.java:35-45, 84-95).
1. Structure (citation-gate pass, grep-verified): the file declares `UserRolesPacketExtension` (UserRolesPacketExtension.java:29).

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
