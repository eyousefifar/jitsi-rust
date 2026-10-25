---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunPacketExtension.java
lang: java
loc: 45
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["stun@google:jingleinfo"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunProvider.java]]"
---
## Purpose

Empty shell element `stun` in the `google:jingleinfo` namespace holding `server` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunPacketExtension.java:27-41). Dead package.

## In the system

Parsed by `StunProvider`. No consumer in the ported stack.

## Behavior notes

1. Element `stun`, namespace `google:jingleinfo`; attribute bag only (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingleinfo/StunPacketExtension.java:29-41).
1. Structure (citation-gate pass, grep-verified): the file declares `StunPacketExtension` (StunPacketExtension.java:25).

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
