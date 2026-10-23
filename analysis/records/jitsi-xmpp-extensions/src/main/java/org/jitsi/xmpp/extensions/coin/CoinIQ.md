---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java
lang: java
loc: 183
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
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/StateType.java]]"
---
## Purpose

XEP-0298/RFC 4575 conference-info IQ root for the legacy COIN package: element `conference-info`, namespace `urn:ietf:params:xml:ns:conference-info`, attributes `entity`, `state`, `version`, optional `sid` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java:32-58).

## In the system

Holds the package namespace constant that all other coin classes copy. No consumer anywhere in the ported stack: zero imports in jicofo, jigasi, jibri, jitsi-videobridge, jitsi-meet, lib-jitsi-meet, or the prosody plugins (grep, 2026-10-22). Legacy of the old Jitsi Desktop SIP client.

## Behavior notes

1. Root element `conference-info` in namespace `urn:ietf:params:xml:ns:conference-info` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java:32-43).
2. Serialization order is `state`, `entity`, `version`, optional `sid`, and the IQ child is written as an empty element — children added via `addExtension` never serialize (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java:93-102).
3. Defaults: `state=full`, `version=0` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/coin/CoinIQ.java:73-78).

## Rust design

Drop. No in-scope producer or consumer emits or parses COIN; stock jitsi-meet clients never see it. The one-paragraph reason per docs/11 3.1: the wire surface is dead upstream, so porting it adds dead protocol code. If SIP conferencing ever needs RFC 4575, it belongs to the `crates/sip` gateway design, not `crates/protocol`. The namespace string is recorded here and in the protocol index for future reference.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: dead code, no data path. |

## Tests and fixtures

None. `tests_to_port` empty: no upstream test exists and the element is not on any live wire path.

## Open questions

none.
