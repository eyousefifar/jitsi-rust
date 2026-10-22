---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt
lang: kt
loc: 265
kind: source
priority: 2
target: focus
subsystem: control.bootstrap
status: done
decision: port
risk: medium
requirements: [R-fc-001, R-fc-010]
touchpoints: ["REST /stats", "REST /debug", "prometheus /metrics"]
rust_crates: [tokio, axum, tracing, metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/HealthConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/RestConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/auth/AuthConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleStats.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/GlobalMetrics.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
---

## Purpose

Bootstrap and teardown of every jicofo service. One instance wires FocusManager, the XMPP services, bridge selection, breweries, health checking, the load redistributor, and the REST interface, and owns the shutdown order (JicofoServices.kt:55-183).

## In the system

Constructed once by `Main` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/Main.java:71-74). Every long-lived component receives its collaborators from this constructor chain. The whole graph is built eagerly in field initializers, in declaration order (JicofoServices.kt:63-158). Most records in this corpus cite these lines; this record is the wiring hub.

## Behavior notes

1. Smack is initialized first, in an init block, before any service starts (JicofoServices.kt:58-61).
2. `FocusManager` starts immediately; the auth authority, when enabled, is started and registered as a FocusManager listener (JicofoServices.kt:63-67).
3. `XmppServices` receives the conference store, the focus manager, the auth authority, and a `hasJibriDetector` callback; the client connection gets the focus manager as a listener (JicofoServices.kt:69-77).
4. `JvbDoctor` is created only when `BridgeConfig.config.healthChecksEnabled`; otherwise a warn is logged (JicofoServices.kt:80-87).
5. A missing `BridgeConfig.config.breweryJid` logs an error and disables bridge detection entirely (JicofoServices.kt:91-100).
6. The jibri and SIP-jibri detectors are optional per config; the SIP detector reuses the client connection, the regular one uses its named connection (JicofoServices.kt:101-118).
7. The health checker is created only when `HealthConfig.config.enabled` and starts immediately (JicofoServices.kt:128-139).
8. The ktor `Application` is created only when `RestConfig.config.enabled`; it gets lambdas for stats and debug state, not direct references (JicofoServices.kt:141-158).
9. Shutdown order is the reverse dependency order: auth authority, health checker, metrics updater, ktor, jvb doctor, load redistributor, detectors, then XMPP (JicofoServices.kt:165-183).
10. `/stats` forces a synchronous metrics refresh first, then merges FocusManager stats at the root and nests `bridge_selector`, jibri/jigasi detectors, jingle, version, and a health block with `slow_health_check` and the last `Result` (JicofoServices.kt:207-239).
11. Debug state exposes `focus_manager`, `bridge_selector`, the three detectors, `av_moderation`, and `conference_iq_handler` as JSON nodes (JicofoServices.kt:241-250).
12. The version info metric is registered statically in the companion (JicofoServices.kt:257-264).

## Rust design

One `FocusServices` struct built by a `bootstrap(config)` function that returns an owned graph; each component is a handle (`Arc<...>`). Shutdown becomes dropping in explicit reverse order or a `shutdown()` method that mirrors lines 165-183. The stats/debug JSON moves to typed structs serialized with serde, keeping the exact key names of lines 208-250 because operators and dashboards parse them (parity surface). `getStats` taking a write lock on the metrics registry is acceptable; it runs on HTTP request only.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Bootstrap code plus on-request JSON assembly. No per-message or per-packet work. |

## Tests and fixtures

No upstream test for this class. Port decision rests on the wiring order facts above plus the component records. A smoke test in `crates/focus` can assert shutdown runs with every optional component disabled.

## Open questions

none
