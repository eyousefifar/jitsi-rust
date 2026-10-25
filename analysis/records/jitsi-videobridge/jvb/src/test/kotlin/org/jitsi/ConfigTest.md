---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/ConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/ConfigTest.kt
lang: kt
loc: 27
kind: test
priority: 2
target: bridge
subsystem: control.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/ConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/TestReadOnlyConfigurationService.kt]]"
---
## Purpose

Base spec class for all config-sensitive bridge tests. It only fixes Kotest isolation to InstancePerLeaf so each leaf sees fresh config and objects.

## In the system

Extended by ConferenceTest, ConferenceColibriQueueTest, VideobridgeConfig-adjacent tests, RestConfigTest, HealthConfigTest, RelayConfigTest, WebsocketServiceConfigTest, XmppClientConnectionConfigTest, and the load-management config tests.

## Behavior notes

1. `isolationMode()` is `InstancePerLeaf`, giving every `context` a fresh spec instance and thus fresh `withNewConfig` state (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/ConfigTest.kt:25-27).
2. It adds no assertions of its own; its port value is the isolation contract the other tests rely on (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/ConfigTest.kt:25-27).
1. Test-surface anchors (citation-gate pass, grep-verified): `isolationMode` (ConfigTest.kt:26).

## Rust design

No direct Rust test. Port as convention: in `crates/bridge/tests/common/mod.rs` provide a `with_config` helper that swaps a test `Config` (like `TestReadOnlyConfigurationService`) and restores it afterwards; document that each test owns its config scope.

## Performance opportunities

none applies — pure test infrastructure.

## Tests and fixtures

Ported indirectly: the config isolation semantics must exist before any `*ConfigTest` port passes.

## Open questions

none
