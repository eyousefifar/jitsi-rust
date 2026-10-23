---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/SIPDialogIDPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/SIPDialogIDPacketExtension.java
lang: java
loc: 104
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["sip@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java]]"
---
## Purpose

COIN `sip` element for SIP dialog identity: optional `display-text`, `call-id`, `from-tag`, `to-tag` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/SIPDialogIDPacketExtension.java:38-58). Dead package.

## In the system

Registered via `DefaultPacketExtensionProvider` from `CoinIQProvider`. No consumer in the ported stack.

## Behavior notes

1. Element `sip`, namespace `urn:ietf:params:xml:ns:conference-info` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/SIPDialogIDPacketExtension.java:33-38).
2. Serialization order: `display-text`, `call-id`, `from-tag`, `to-tag` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/SIPDialogIDPacketExtension.java:92-103).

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
