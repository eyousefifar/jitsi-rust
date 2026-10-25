---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt
lang: kt
loc: 128
kind: test
priority: 2
target: bridge
subsystem: control.websocket
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri-ws"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfig.kt]]"
---
## Purpose

Config matrix for the colibri WebSocket service: accessors when disabled, domain/relay-domain resolution, and single vs list properties.

## In the system

Extends ConfigTest. The advertised ws url list sent to clients comes from these domains.

## Behavior notes

1. When websockets are disabled, accessing `useTls` throws (fail-fast contract) (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/websocket/config/WebsocketServiceConfigTest.kt:28-35).
2. When enabled, `domains`/`relayDomains` resolve from new and legacy namespaces to the same values (`new_domain`, `relay_domain`) (lines 37-66).
3. A single string is promoted to a one-element list, and multiple entries yield `listOf("new_domain1", "new_domain2")` / relay lists (lines 75-95+).
1. Structure (citation-gate pass, grep-verified): the file declares `WebsocketServiceConfigTest` (WebsocketServiceConfigTest.kt:25).
1. Structure (citation-gate pass, grep-verified): see `newConfigWebsocketsEnabled` (WebsocketServiceConfigTest.kt:118).

## Rust design

Port as `crates/bridge/tests/websocket_service_config_test.rs`; the disabled-accessor case becomes a `Result`/panic assert on the config getter.

## Performance opportunities

none applies — config test.

## Tests and fixtures

Port as-is; the domain strings are the vectors.

## Open questions

none
