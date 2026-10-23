---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt
lang: kt
loc: 24
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/UtilTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/UtilTest.kt]]"
---
## Purpose

One helper: an extension function `ColibriStatsExtension.getDouble(name)` that reads a named statistic from a bridge's Colibri stats presence and parses it as a `Double`, returning null on any failure (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt:20-24). It bridges the stringly-typed stats payload into the numeric types selection uses.

## In the system

Bridges publish statistics in MUC presence via the brewery (docs/03-control-plane.md#3 step 5; R-fc-006). `Bridge.setStats` parses that presence and is the only caller: `stress_level` at Bridge.kt:185 and `average_participant_stress` at Bridge.kt:189. Those values drive `correctedStress` and `isOverloaded` (Bridge.kt:326-338), which every selection strategy consumes ([jicofo:.../BridgeSelector.kt], strategies).

## Behavior notes

1. The parse is `getValueAsString(name)?.toDouble()` inside a try/catch over all exceptions, returning null when the stat is absent, null-valued, or not a number (Util.kt:20-24). The upstream test pins: int-valued stats parse, string `"5"` parses, non-numeric strings and absent names yield null (UtilTest.kt:22-30).

## Rust design

Do not port this as an extension; fold it into the stats-presence decoder in `crates/focus`. A `fn stat_f64(stats: &ColibriStats, name: &str) -> Option<f64>` with identical semantics: `None` for missing keys or parse failures. In Rust, the parse failure branch is the only fallible one; keep the catch-all behavior so a malformed stat degrades to `None` instead of dropping the whole presence update (fact 1). The stats presence element itself is a `crates/protocol` type (colibri stats extension; docs/04-protocol-reference.md "colibri family").

## Performance opportunities

None applies. Runs once per bridge stats presence update (order: once per bridge per stats interval), not per packet or per join (checklist item 5).

## Tests and fixtures

Port `UtilTest.kt` semantics into the Rust stats-decoder tests: int value, numeric string, non-numeric string, missing key. No wire fixtures needed; the ColibriStatsExtension input can be built in memory.

## Open questions

none
