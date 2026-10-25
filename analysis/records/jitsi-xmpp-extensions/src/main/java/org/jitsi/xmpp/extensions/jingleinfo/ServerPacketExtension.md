---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/ServerPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingleinfo/ServerPacketExtension.java
lang: java
loc: 105
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["server@google:jingleinfo"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/RelayProvider.java]]"
---
## Purpose

`server` element with attributes `host`, `udp`, `tcp`, `tcpssl` — a STUN/relay server address in the legacy jingleinfo protocol (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/ServerPacketExtension.java:28-35). Dead package.

## In the system

Child of `stun`/`relay`. No consumer in the ported stack.

## Behavior notes

1. Port getters use raw `Integer.parseInt` on the attribute string — junk or missing text throws `NumberFormatException` ("null") (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/ServerPacketExtension.java:46-62).
1. Structure (citation-gate pass, grep-verified): the file declares `ServerPacketExtension` (ServerPacketExtension.java:25).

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
