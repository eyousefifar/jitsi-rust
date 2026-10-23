---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt
lang: kt
loc: 60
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecConfigTest.kt]]"
---
## Purpose

Pins `JicofoConfig` defaults and the legacy-over-new config precedence for `local-region` and SCTP.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]. Uses the `withLegacyConfig`/`withNewConfig` test helpers from jitsi-metaconfig.

## Behavior notes

1. `localRegion` is null with no config, `legacy` with legacy property `org.jitsi.jicofo.BridgeSelector.LOCAL_REGION`, and `new` with HOCON `jicofo { local-region=new }` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt:27-39).
2. When both configs set `local-region`, the legacy value `legacy` wins over the new value `new` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt:40-46).
3. SCTP is enabled by default and disabled by HOCON `jicofo { sctp { enabled=false } }` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt:49-58).

## Rust design

Port into the `crates/focus` config tests. Represent legacy-over-new precedence as an explicit fallback chain in the config loader (see [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]); the test vectors are the three literal config strings above, kept verbatim.

## Performance opportunities

None applies. Config is read once at startup; docs/10 section 5 checklist has no data-path item here.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. Needs a HOCON-plus-legacy-properties test harness equivalent to `withNewConfig`/`withLegacyConfig` before the port passes.

## Open questions

none.
