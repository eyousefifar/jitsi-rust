---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt
lang: kt
loc: 27
kind: source
priority: 1
target: bridge
subsystem: control.rest
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: ["colibri REST", "stats JSON"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt]]"
---

## Purpose

The enum of the bridge's REST API groups: COLIBRI, DEBUG, DRAIN, HEALTH, PROMETHEUS, RTCSTATS, SHUTDOWN, VERSION (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestApis.kt:18-27). Each name is one independently toggleable servlet/resource group.

## In the system

Consumed only by [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/RestConfig.kt]] (its `isEnabled(api)` switch, RestConfig.kt:101-110) and the Jersey `Application`, which registers servlets per enabled group (rest/root/Application.java:54-66, using `config.isEnabled(RestApis.HEALTH/VERSION/PROMETHEUS)`).

## Behavior notes

1. Eight fixed groups; the names are the stable identifiers used by `RestConfig.isEnabled` (RestApis.kt:18-27; RestConfig.kt:101-110).
2. RTCSTATS has an enum entry but is not registered in `Application` (Application.java registers only HEALTH, VERSION, PROMETHEUS from this enum); its wiring is `unverified` in this tree — possibly handled by the rtcstats module elsewhere or dead.

## Rust design

An enum reused as the key type for the HTTP router's per-group enable flags. Fold into the `RestConfig` module of the bridge crate's admin API; no separate type is needed if the router gates routes directly. Decision: port as part of RestConfig (same module in Rust).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Static enum; zero runtime cost |

## Tests and fixtures

No dedicated upstream test for this enum itself; that is the written reason for empty `tests_to_port`. `RestConfigTest.kt` (listed in the RestConfig record) covers the enable logic.

## Open questions

- Where RTCSTATS is served (search the whole tree for the rtcstats REST wiring before implementing it). Currently unverified.
