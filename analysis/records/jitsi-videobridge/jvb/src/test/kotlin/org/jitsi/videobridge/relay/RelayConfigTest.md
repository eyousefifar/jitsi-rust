---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt
lang: kt
loc: 59
kind: test
priority: 2
target: bridge
subsystem: control.relay
status: done
decision: port
risk: low
requirements: []
touchpoints: ["relay config"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
---
## Purpose

Config test for relays: default-disabled `enabled`, legacy/new property precedence, and `relayId` resolution.

## In the system

Extends ConfigTest with `withNewConfig` blocks. RelayConfig gates Relay/RelayEndpointSender creation.

## Behavior notes

1. `enabled` defaults to false; either the legacy or the new property name alone enables it (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt:24-45).
2. When both property names are present with conflicting values, the test pins which one wins (lines 38-45).
3. `relayId` reads from either namespace, "abc" then "xyz" (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt:47-55).
1. Structure (citation-gate pass, grep-verified): the file declares `RelayConfigTest` (RelayConfigTest.kt:21).

## Rust design

Port as `crates/bridge/tests/relay_config_test.rs` with the two-layer config source; assert default false and precedence order.

## Performance opportunities

none applies — config test.

## Tests and fixtures

Port as-is; property names and values are the vectors.

## Open questions

none
