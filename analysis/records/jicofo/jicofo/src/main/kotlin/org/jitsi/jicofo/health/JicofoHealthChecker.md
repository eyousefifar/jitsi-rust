---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt
lang: kt
loc: 187
kind: source
priority: 2
target: focus
subsystem: control.health
status: done
decision: port
risk: medium
requirements: [R-fc-010]
touchpoints: ["XEP-0199 ping", "REST /about/health"]
rust_crates: [tokio, rand, metrics]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/HealthConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
---

## Purpose

Periodic end-to-end health check of jicofo. It is a `HealthCheckService` whose check creates a real test conference and pings every XMPP provider (JicofoHealthChecker.kt:46-51, 100-145).

## In the system

Created and started by `JicofoServices` when `HealthConfig.config.enabled` (JicofoServices.kt:128-139); queried by the ktor `/about/health` route (Application.kt:135-149) and by `/stats` (JicofoServices.kt:222-238). The periodic driver is `org.jitsi.health.HealthChecker` with interval, timeout, maxCheckDuration from config and a hard 5-minute stale-result window (JicofoHealthChecker.kt:58-66).

## Behavior notes

1. The check fails hard when `bridgeSelector.operationalBridgeCount <= 0`, with the total bridge count in the message (JicofoHealthChecker.kt:101-107).
2. The test room name is `<prefix>-<random long>`, regenerated until it does not collide with an existing conference (JicofoHealthChecker.kt:110-116, 187).
3. The test conference is requested with an empty property map, `Level.WARNING` logging, and `includeInStatistics = false` so it never pollutes stats (JicofoHealthChecker.kt:120-127).
4. A `NoResponseException` from the test conference counts as a soft failure (hardFailure = false) because load alone can cause it; any other start failure is hard (JicofoHealthChecker.kt:127-136).
5. XMPP pings go through a sync stanza listener with a 5-second latch; this deliberately exercises a different path than the IQ-response collectors, so a blocked reader thread fails the check (JicofoHealthChecker.kt:147-176).
6. Providers without a configured `xmppDomain` are skipped (JicofoHealthChecker.kt:157-161).
7. A check that takes longer than `maxCheckDuration` logs an error and increments `totalSlowHealthChecks`, exposed in `/stats` (JicofoHealthChecker.kt:78-88; JicofoServices.kt:224).
8. The last `Result` (success, hardFailure, responseCode, sticky, message) is cached by the driver; `/about/health` maps it to HTTP status `responseCode ?: (hard ? 500 : 503)` (Application.kt:137-147).
9. Metric `healthy` is a boolean gauge updated after every check (JicofoHealthChecker.kt:86, 178-184).

## Rust design

A `HealthService` in `crates/focus`: an interval task storing the last `Result` in an `ArcSwap`. The check is an async function: bridge-count gate, spawn a real conference through the focus state machine with stats excluded, then a 5-second timed XMPP ping per provider (`tokio::time::timeout`). Keep the hard/soft failure split and the 5-minute stale window so load balancers see the same statuses (R-fc-010).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Run provider pings concurrently instead of sequentially | Bounded check latency at many XMPP providers | low | The check holds no locks while waiting; sequential pings extend worst-case check duration by providers x 5 s (JicofoHealthChecker.kt:139-142). Keep result order deterministic. |

## Tests and fixtures

No upstream test. Port tests: bridge-gate hard failure, name-collision loop, ping-timeout soft failure, slow-check counter. Fixture: a scripted XMPP server that answers or withholds the ping.

## Open questions

- `org.jitsi.health.HealthChecker` (jitsi-utils) semantics for `sticky` and `responseCode` were not read (unverified); confirm in the jitsi-utils dependency when defining the Rust `Result` type.
