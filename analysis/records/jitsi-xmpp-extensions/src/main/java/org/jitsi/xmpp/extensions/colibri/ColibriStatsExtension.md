---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java
lang: java
loc: 701
kind: source
priority: 2
target: protocol
subsystem: protocol.misc
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002]
touchpoints: ["stats@http://jitsi.org/protocol/colibri", "stat@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtensionTest.java"]
fixtures_needed: ["xmpp/colibri-stats.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/AbstractPacketExtension.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
---
## Purpose

The colibri v1 `stats` extension: element `stats` in namespace `http://jitsi.org/protocol/colibri`, a flat list of `<stat name value/>` children (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:48-54, 592-640). This file is also the canonical registry of ~70 bridge statistic names — the wire-visible parity surface for jicofo's bridge selector.

## In the system

jvb serializes its stats into this extension; jicofo's `Bridge`/`BridgeSelector` reads `conferences`, `participants`, `region`, `drain`, `graceful_shutdown` etc. from parsed `ColibriStatsExtension` objects (12 imports across jicofo; jvb registers the provider at jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:47).

## Behavior notes

1. Stat names are string constants here (lines 59-446): `bit_rate_download`, `conferences`, `octo_conferences`, `conference_sizes`, `cpu_usage`, `largest_conference`, `loss_rate_download/upload`, `octo_*`, `participants`, `region`, `relay_id`, `graceful_shutdown`, `drain`, `supports_sip`, `supports_transcription`, `current_timestamp`, `total_*` family, `used_memory`, `version`, `release`, `videochannels`, `videostreams`, `total_dominant_speaker_changes`.
2. Inner `Stat` is element `stat` with attributes `name`, `value`; `toXML` returns the empty string when either is null — a null-valued stat silently disappears from the wire (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:592-640).
3. `getValueAsInt` parses leniently: junk text logs an error and returns null instead of throwing (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:452-464, 581-584).
4. `getStat` is a linear scan over children by name (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:526-537).
5. `clone` deep-copies via reflection plus per-`Stat` clone (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:480-495).

## Rust design

`crates/protocol`: `ColibriStats { stats: IndexMap<String, StatValue> }` with `StatValue` enum (Int/String/Bool) — the typed map replaces the child-extension list and the linear scan (fact 4). Keep the ~70 name constants as a `stats` module of `&str` consts for parity. Null-value drop (fact 2) is preserved: never serialize a stat with a `None` value. `getValueAsInt` returns `Option<i64>` and never panics (fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pre-sized serialization into `BytesMut`; one write per stat row | Removes string-builder churn for ~70 stats per report | low | Checklist items 1-2: jicofo polls every bridge periodically; at 10x bridges the report builds dominate over parse. |

## Tests and fixtures

Port `ColibriStatsExtensionTest.java`. Fixture `xmpp/colibri-stats.xml`: a stats list containing an int stat, a string stat, a bool stat, and a null-value stat to pin facts 2-3.

## Open questions

1. Which stat names does jicofo actually consume at runtime (vs the ~70 defined)? Resolve by grepping `getValue`/`getStat` call sites in jicofo during `crates/focus` work; unused names still need serialization parity but not typed accessors. resolved: focus consumers verified by grep: JigasiDetector reads the stats for jigasi detection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt) and jicofo registers the provider in its Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt); unused names need serialization parity only, as the record already states
