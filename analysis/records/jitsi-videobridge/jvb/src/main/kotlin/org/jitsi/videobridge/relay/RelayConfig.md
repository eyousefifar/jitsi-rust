---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt
lang: kt
loc: 46
kind: source
priority: 1
target: bridge
subsystem: control.relay
status: done
decision: port
risk: low
requirements: [R-tp-001]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [config]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt]]"
---

## Purpose

Config holder for the Octo/relay subsystem. Three values: whether relays are enabled, this bridge's region, and this bridge's relay id. Each value accepts legacy `videobridge.octo.*` names plus new `videobridge.relay.*` names (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt:23-40).

## In the system

A singleton (`RelayConfig.config`, RelayConfig.kt:42-45). Consumers across the tree: `Colibri2ConferenceHandler` gates relay creation on `enabled` (colibri2/Colibri2ConferenceHandler.kt:99-109 area), `RelayedEndpoint.sendVideoConstraints` signs with `RelayConfig.config.relayId` (relay/RelayedEndpoint.kt:154-162), `ColibriWebSocketService` builds relay URLs with the server id, `VideobridgeStatisticsShim` exports `relay_id`/`region` when enabled (stats/VideobridgeStatisticsShim.kt:226-228, 243-245), and `Exporter` reads it. [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]] itself takes `iceControlling`/`useUniquePort` from the colibri2 request, not from this config.

## Behavior notes

1. `enabled` reads `videobridge.octo.enabled` or `videobridge.relay.enabled` from the new config (RelayConfig.kt:24-27).
2. `region` is optional and additionally accepts the very old system-property style `org.jitsi.videobridge.REGION` from legacy config (RelayConfig.kt:29-33).
3. `relayId` is required and falls back to the legacy `videobridge.octo.bind-address` property (RelayConfig.kt:35-40). There is no default; a missing value throws a config error when first read.
4. `region` may be null; when present it is exported as the `region` stat and used in region-aware bridge selection upstream (RelayConfig.kt:29-33; stats/VideobridgeStatisticsShim.kt:243-245).

## Rust design

Three typed fields in the bridge crate's config struct, loaded once at startup: `relay_enabled: bool`, `region: Option<String>`, `relay_id: String`. Implement the legacy-name fallback chain at parse time in upstream order: metaconfig tries the first-listed property first, so the legacy `videobridge.octo.*` name wins over the new `videobridge.relay.*` name, and for region the legacy `org.jitsi.videobridge.REGION` env/system property wins over both (RelayConfig.kt:25-26, 30, 31-32, 36-39). Getting this backwards is a deployment-visible change. Fail startup when `relay_id` is missing and relays are enabled. No runtime reload; upstream also binds these once.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Config read once at startup; zero hot-path involvement |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/relay/RelayConfigTest.kt` (new-config names, legacy fallbacks). No fixtures needed; a config-file fixture doubles as the parse test.

## Open questions

none.
