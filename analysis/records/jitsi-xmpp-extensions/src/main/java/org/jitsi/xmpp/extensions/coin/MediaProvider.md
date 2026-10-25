---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java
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
touchpoints: ["media@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/ParsingUtils.java]]"
---
## Purpose

Parser for the COIN `media` element. Dead package; parse-rule inventory only.

## In the system

Called from `EndpointProvider`. No consumer in the ported stack.

## Behavior notes

1. `id` attribute required; missing throws `RequiredAttributeMissingException` with a message mentioning "src-id element" (stale message; the check is the `id` attribute) (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java:53-61).
2. Children `display-text`, `label`, `src-id`, `status`, `type` read via `ParsingUtils.parseText`; unknown children skipped; ends at `media` END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/MediaProvider.java:71-100).
1. Structure (citation-gate pass, grep-verified): the file declares `MediaProvider` (MediaProvider.java:30).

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
