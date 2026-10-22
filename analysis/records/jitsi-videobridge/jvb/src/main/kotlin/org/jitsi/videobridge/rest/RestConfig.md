---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt
lang: kt
loc: 116
kind: source
priority: 1
target: bridge
subsystem: control.rest
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["colibri REST", "colibri-ws"]
rust_crates: [config]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
---

## Purpose

Per-API enable flags for the bridge's REST surface plus the "is anything enabled" check that decides whether the public HTTP server starts at all (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt:94-99). Covers COLIBRI, DEBUG, HEALTH, SHUTDOWN, DRAIN, RTCSTATS, VERSION, PROMETHEUS.

## In the system

Singleton (`RestConfig.config`, RestConfig.kt:112-115). `Main` reads `JettyBundleActivatorConfig` separately for the server itself, and `Application` gates servlet registration on `isEnabled(api)` (rest/root/Application.java:31, 54-66). [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt]] is the key type.

## Behavior notes

1. COLIBRI enable is a three-way AND of history: command line (set as `videobridge.apis.rest.enabled`), new config, and legacy `org.jitsi.videobridge.ENABLE_REST_COLIBRI`, which defaults to true and thus only ever disables (RestConfig.kt:23-44).
2. SHUTDOWN additionally requires the COLIBRI API to be enabled — a documented historical coupling (RestConfig.kt:64-73).
3. DEBUG defaults on ("currently defaults to being enabled, but that might change") (RestConfig.kt:46-52); HEALTH, DRAIN, RTCSTATS, VERSION, PROMETHEUS are plain new-config booleans (RestConfig.kt:54-92).
4. `isEnabled()` (no arg) ORs colibri/debug/health/shutdown/drain/version/prometheus only (RestConfig.kt:98-99) — `rtcstatsEnabled` is NOT in that OR, so RTCSTATS alone enabled does not start the HTTP server upstream. The Rust port must keep it out of the gate or record the deviation.
5. Port rules for defaults: any flag whose config value is absent throws in upstream metaconfig (no defaults except the legacy COLIBRI true); see RestConfigTest.kt for the expected precedence.

## Rust design

A `RestConfig` struct in the bridge crate: eight booleans resolved at startup, with the two composition rules (COLIBRI AND, SHUTDOWN AND COLIBRI) as functions. Keep the debug-enabled default behavior explicit and test the legacy-name precedence. The Rust admin HTTP server starts only when any group is enabled, matching `isEnabled()`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Startup-time config only |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/rest/RestConfigTest.kt`. No wire fixtures needed.

## Open questions

none.
