---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt
lang: kt
loc: 126
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri REST"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.md]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.md]]"
---

## Purpose

Pins which REST APIs are enabled by default and the legacy/new config switches for each API.

## In the system

Extends ConfigTest. Defaults matter for deployment parity: COLIBRI off, DEBUG/HEALTH/DRAIN/VERSION/PROMETHEUS on, SHUTDOWN off.

## Behavior notes

1. Defaults: `RestApis.COLIBRI` disabled; DEBUG, HEALTH, DRAIN, VERSION, PROMETHEUS enabled; SHUTDOWN disabled (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt:27-51).
2. New-config keys enable/disable each API, e.g. colibri via the new namespace (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt:53-80).
3. Legacy system properties still work: `org.jitsi.videobridge.ENABLE_REST_COLIBRI=false`, `org.jitsi.videobridge.ENABLE_REST_SHUTDOWN=true` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt:82-120).

## Rust design

Port as `crates/bridge/tests/rest_config_test.rs` with a two-layer config source; keep the default table as a Rust match and the legacy property strings as vectors.

## Performance opportunities

none applies — config test.

## Tests and fixtures

Port as-is; the default-enabled set is the compatibility-critical vector.

## Open questions

none
