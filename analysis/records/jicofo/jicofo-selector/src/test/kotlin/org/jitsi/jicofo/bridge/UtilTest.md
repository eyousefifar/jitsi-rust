---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/UtilTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/UtilTest.kt
lang: kt
loc: 41
kind: test
priority: 2
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt]]"

---
## Purpose

Spec for `ColibriStatsExtension.getDouble`: tolerant numeric stat extraction.

## In the system

Tests the bridge stats helper in [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt]] against typed and string stat values.

## Behavior notes

1. `getDouble` coerces int, double, and numeric-string stats to double; a non-numeric string or missing key returns null (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/UtilTest.kt:26-38).
1. Structure (citation-gate pass, grep-verified): the file declares `UtilTest` (UtilTest.kt:23).

## Rust design

Port as `fn get_double(stats: &StatMap, key: &str) -> Option<f64>` in `crates/focus`; stats arrive as parsed colibri2 stats from `crates/protocol`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
