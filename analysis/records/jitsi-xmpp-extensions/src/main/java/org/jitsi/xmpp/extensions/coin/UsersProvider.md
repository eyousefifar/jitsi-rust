---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UsersProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/UsersProvider.java
lang: java
loc: 94
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["users@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UsersPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UserProvider.java]]"
---
## Purpose

Parser for `users`. Dead package; parse-rule inventory only.

## In the system

Instantiated as a field of `CoinIQProvider`. No consumer in the ported stack.

## Behavior notes

1. Reads the `state` attribute (using `UserPacketExtension.STATE_ATTR_NAME`, same string) with `full` default and sets it back on the extension (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UsersProvider.java:58-70).
2. Each `user` child parses via a fresh `UserProvider`; unknown children skipped; ends at `users` END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/UsersProvider.java:72-91).
1. Structure (citation-gate pass, grep-verified): the file declares `UsersProvider` (UsersProvider.java:30).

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
