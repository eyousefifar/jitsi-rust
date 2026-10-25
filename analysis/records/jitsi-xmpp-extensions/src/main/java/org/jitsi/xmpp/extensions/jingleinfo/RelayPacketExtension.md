---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayPacketExtension.java
lang: java
loc: 100
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["relay@google:jingleinfo"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayProvider.java]]"
---
## Purpose

`relay` element with a `token` child and `server` children — the old Google relay allocation (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayPacketExtension.java:27-33). Dead package.

## In the system

Parsed by `RelayProvider`. No consumer in the ported stack.

## Behavior notes

1. Custom `toXML`: `<relay>` with optional `<token>` then children — a hand-rolled serializer that bypasses the attribute map (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayPacketExtension.java:46-64).
1. Structure (citation-gate pass, grep-verified): the file declares `RelayPacketExtension` (RelayPacketExtension.java:28).

## Rust design

Drop. Dead wire surface (see [JingleInfoQueryIQ.md](JingleInfoQueryIQ.md)); no Rust code.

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
