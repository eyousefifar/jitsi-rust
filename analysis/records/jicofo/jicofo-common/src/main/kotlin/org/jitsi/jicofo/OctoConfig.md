---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/OctoConfig.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/OctoConfig.kt
lang: kt
loc: 40
kind: source
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: []
rust_crates: [config, serde]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt]]"
---
## Purpose

Octo (inter-bridge relay) flags on the focus side: whether octo is enabled, whether mixed bridge versions are allowed, and whether SCTP datachannels are used over octo (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/OctoConfig.kt:23-34).

## In the system

A per-instance singleton `OctoConfig.config` (OctoConfig.kt:36-39). Readers: `BridgeSelector` for `allowMixedVersions` and `enabled` (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:196, 220), `Colibri2Session` for `sctpDatachannels` (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:536), `ColibriV2SessionManager` for `enabled` (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt:617).

## Behavior notes

1. `enabled` reads `jicofo.octo.enabled`; the test pins default false (OctoConfig.kt:24-26; OctoConfigTest.kt "default").
2. `allowMixedVersions` reads `jicofo.octo.allow-mixed-versions`; it gates accepting bridges of different versions in the selector (OctoConfig.kt:28-30; BridgeSelector.kt:196).
3. `sctpDatachannels` reads `jicofo.octo.sctp-datachannels`; used when configuring octo channels (OctoConfig.kt:32-34; Colibri2Session.kt:536).
4. The upstream test comment states the jicofo and JVB octo flags MUST be in sync or bridges crash on unknown octo channels (OctoConfigTest.kt, "Enabled flag" comment). The port must surface this as an operational note, not enforce it.

## Rust design

Three bool fields on the focus config struct (docs/07 `config` crate), keys `octo.enabled`, `octo.allow-mixed-versions`, `octo.sctp-datachannels`, defaults false. Read once at startup, pass by value to the selector and colibri client; no global singleton needed.

## Performance opportunities

none applies. Startup-time config; nothing per message.

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/OctoConfigTest.kt`: default false, explicit false, explicit true. No fixtures.

## Open questions

none.
