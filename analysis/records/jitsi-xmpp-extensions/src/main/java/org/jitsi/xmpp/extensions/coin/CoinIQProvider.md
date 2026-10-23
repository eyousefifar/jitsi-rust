---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java
lang: java
loc: 194
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: drop
risk: low
requirements: [R-pr-001]
touchpoints: ["conference-info@urn:ietf:params:xml:ns:conference-info"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/DefaultPacketExtensionProvider.java]]"
---
## Purpose

Parser for the COIN `conference-info` IQ over `SafeParseIqProvider` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java:32-33). Dead package; record kept for the parse-rule inventory.

## In the system

Its constructor also registers six child providers into the global Smack `ProviderManager` as a side effect of construction (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java:69-105) — a pattern the Rust port must not copy. No external consumer.

## Behavior notes

1. Root attributes: `entity` (may be null), `version` parsed with `Integer.parseInt` (crashes on junk), `state` via `StateType.parseString` with `full` default, `sid` optional (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java:121-139).
2. Children dispatched on element name only (namespace ignored): `conference-description`, `users`, `conference-state`, `uris`, `sidebars-by-val` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java:151-180).
3. Unknown children are skipped silently; parsing ends at the `conference-info` END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java:183-189).

## Rust design

Drop. Dead wire surface with zero consumers (see [CoinIQ.md](CoinIQ.md)). No Rust code.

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
