---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java
lang: java
loc: 137
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["stats@http://jitsi.org/protocol/colibri", "stat@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/colibri-stats.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---
## Purpose

Parses the `stats` IQ/extension; registers itself plus extension providers for `stats` and `stat` in its constructor (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java:27-41). Registered by both jvb and jicofo at Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:90).

## In the system

The parse result feeds jicofo's bridge stats polling and jvb's stats responses.

## Behavior notes

1. Namespace gate: element `stats` AND namespace `http://jitsi.org/protocol/colibri` must both match, else returns null (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java:48-53).
2. Each `stat` child reads only the `name` and `value` attributes into a fresh `Stat`; nested children of a stat are ignored (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java:62-79).
3. Stats are appended to the IQ at the stat's END_ELEMENT; parsing ends at the root END_ELEMENT (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java:80-93).
4. Attribute values stay strings at parse time; typing happens later via `getValueAsInt` (see ColibriStatsExtension record fact 3).

## Rust design

`fn parse_stats_iq(input) -> Result<ColibriStats, ParseError>` in `crates/protocol` reusing the stats type; error variants `WrongNamespace`, `Malformed`. Facts 1-3 are the contract.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one IQ per poll cycle, ~70 small rows; covered by the extension record's serialization row. |

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

none.
