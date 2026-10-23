---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java
lang: java
loc: 67
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["stats@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri-stats.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java]]"
---
## Purpose

IQ wrapper (`result`) around a `ColibriStatsExtension` payload: same element `stats`, same colibri namespace (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java:16-39).

## In the system

Constructed by `ColibriStatsIqProvider` on parse; jvb's Smack bootstrap registers the provider (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:47). No direct external imports of this class.

## Behavior notes

1. The IQ serializes as `<stats xmlns=...>` with the extension's `toXML` appended inside — i.e. stat children directly under the IQ element, no nested `stats` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java:33-39).
2. `addStat` delegates to the private `backEnd` extension (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java:41-44).

## Rust design

Fold into the `crates/protocol` stats type: the IQ form is just `ColibriStats` with an IQ envelope. No separate struct.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: thin wrapper, one object per stats poll. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
