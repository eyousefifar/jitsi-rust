---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt
lang: kt
loc: 128
kind: test
priority: 2
target: focus
subsystem: focus.config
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"

---
## Purpose

Config spec for `jicofo.bridge.*`: participant limits, selection strategy, health checks, region groups.

## In the system

Acceptance check for [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]].

## Behavior notes

1. Defaults: maxBridgeParticipants 80, per-interval limit -1 (disabled), interval 1 minute (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:34-39).
2. New keys `jicofo.bridge.max-bridge-participants-per-interval` and `-interval` apply (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:40-50); legacy keys still load (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:51-55); legacy wins over new when both set (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:61-67).
3. `selection-strategy` instantiates by class name: default Single, legacy Split, new RegionBased (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:68-84).
4. Health check interval/retryDelay durations (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:85-90).
5. `region-groups` lists expand to a member->group-set map; unknown regions map to themselves; null maps to empty (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeConfigTest.kt:91-112).

## Rust design

Port as a `crates/focus` config struct; region-group expansion is a pure function over `Vec<Vec<String>>`. Strategy-by-name becomes an enum (`single|split|region_based|visitor`) instead of reflection.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
