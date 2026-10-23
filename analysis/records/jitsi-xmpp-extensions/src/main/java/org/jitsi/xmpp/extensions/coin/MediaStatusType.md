---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaStatusType.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/MediaStatusType.java
lang: java
loc: 44
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["status@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java]]"
---
## Purpose

Plain enum `recvonly`, `sendonly`, `sendrecv`, `inactive` for COIN media status (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaStatusType.java:28-43). Dead package; note the fields that would use it (`MediaPacketExtension.status`) store raw strings instead — the enum has no users.

## In the system

No consumer anywhere. Dead even within the dead package.

## Behavior notes

1. Enum constants only; no `parseString`, no `toString` override (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaStatusType.java:23-43).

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
