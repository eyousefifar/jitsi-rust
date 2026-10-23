---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java
lang: java
loc: 128
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["endpoint@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java]]"
---
## Purpose

Parser for the COIN `endpoint` element. Dead package; parse-rule inventory only.

## In the system

Called from `UserProvider`. No consumer in the ported stack.

## Behavior notes

1. `state` attribute parsed via `StateType.parseString` with `full` default, then written back as an attribute (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java:58-70).
2. `disconnection-method` text is read with raw `parser.getText()` instead of `ParsingUtils.parseText` — split text chunks or whitespace-only first chunks yield junk or a throw (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java:84-87 vs 88-91). Upstream defect.
3. Children `call-info` and `media` parse into child extensions; unknown children skipped (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/EndpointProvider.java:96-114).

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
