---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt
lang: kt
loc: 302
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: medium
requirements: [R-fc-005, R-fc-006, R-fc-010]
touchpoints: ["stats presence (http://jitsi.org/protocol/colibri)"]
rust_crates: [tokio, serde_json, prometheus, tracing]
perf_items: 2
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/bridge/BridgePinTest.kt"
fixtures_needed: ["brewery-presence/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/HealthCheckListener.kt]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeSelectorTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/DebugStateTest.kt]]"
---
## Purpose

`BridgeSelector` is the registry of live bridges and the entry point for bridge selection. It tracks bridges by JID, applies health-check results, orders and filters candidates, and delegates the final choice to the configured `BridgeSelectionStrategy` (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:33-57).

## In the system

`JicofoServices` constructs it and wires the brewery detector and `JvbDoctor` to it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:79-100). `ColibriV2SessionManager.doAllocate` calls `selectBridge` per participant allocation (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt:606-616; docs/03-control-plane.md#3 step 6). `JicofoHealthChecker` fails the focus health check when `operationalBridgeCount <= 0` (jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/health/JicofoHealthChecker.kt:101). It implements `HealthCheckListener` for [[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]] and exposes `EventHandler` events for the doctor and the load redistributor.

## Behavior notes

1. `addJvbAddress`: an existing bridge gets `setStats`, and a transition into `SHUTTING_DOWN` fires `bridgeIsShuttingDown` once; a new JID creates a `Bridge`, increments `bridge_count`, and fires `bridgeAdded` (BridgeSelector.kt:85-103).
2. `removeJvbAddress` removes the bridge, increments `bridge_selector_lost_bridges` unless it was in graceful shutdown or shutting down, marks it removed (clearing per-bridge metrics), and fires `bridgeRemoved` (BridgeSelector.kt:110-122).
3. `healthCheckPassed` sets `isOperational = true` (BridgeSelector.kt:124-126).
4. `healthCheckFailed` sets `isOperational = false` and fires `bridgeFailedHealthCheck`, which moves conferences away from the bridge (BridgeSelector.kt:128-133).
5. `healthCheckTimedOut` only sets `isOperational = false`. No conference moves. The inline comment justifies this: intermittent jicofo-bridge network failure should not mass-move conferences, and if the bridge is truly down, endpoint ICE-failure reports trigger the move instead (BridgeSelector.kt:135-150).
6. `selectBridge` version pinning: the conference's first bridge's `fullVersion` wins; an explicit `version` argument that disagrees returns null; when Octo `allow-mixed-versions` is false, candidates are filtered to that exact `fullVersion` (BridgeSelector.kt:161-178, 196-202).
7. Candidate filtering order: copy and sort all bridges (load order), keep operational, drop `SHUTTING_DOWN`, then version filter, then prefer non-draining if any exist, then prefer non-graceful-shutdown if any exist; each empty result logs a specific warning and returns null (BridgeSelector.kt:180-214).
8. The final call is `bridgeSelectionStrategy.select(candidates, conferenceBridges, participantProperties, OctoConfig.config.enabled)` (BridgeSelector.kt:216-221).
9. Event handlers run through a single-threaded `AsyncEventEmitter` executor; events fire outside the caller's lock (BridgeSelector.kt:46-52).
10. `updateMetrics` is registered as a metrics-updater task and refreshes shutdown/operational/version-count gauges plus per-bridge `failing_ice` (BridgeSelector.kt:65-67, 248-253).
11. `stats` and `debugState` expose counts and per-bridge debug state as JSON (BridgeSelector.kt:224-246).
12. `ConferenceBridgeProperties` carries `participantCount`, `visitor`, `recentlyAddedParticipantCount`; `ParticipantProperties` carries `region`, `visitor` (BridgeSelector.kt:289-302).

## Rust design

One `BridgeSelector` actor owning `HashMap<Jid, Arc<Bridge>>`, the strategy object, and a broadcast/observer list replacing the `AsyncEventEmitter`. Inputs arrive as messages: brewery presence up/down (from the detector), health-check results (from the doctor), and `select_bridge` requests from the Colibri2 manager. Selection stays synchronous inside the actor, mirroring the upstream `@Synchronized` shape; the reply is a `oneshot` so the allocation task can await without blocking a worker. The manager keeps the same "select, then send IQ outside the lock" split (ColibriV2SessionManager.kt:604-605).

Events become messages on per-subscriber mpsc channels (doctor, load redistributor), preserving fact 9's "never under the lock" property. Health-check result handling keeps the failed/timed-out asymmetry (facts 4-5); it is behavior clients observe through conference moves. `serde_json` only for the debug/stats endpoints; `prometheus` gauges per the [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt]] record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Maintain the sorted, filtered candidate list incrementally on state changes instead of copy+sort per `selectBridge` | Removes an O(n log n) sort per join | medium | docs/10-performance-playbook.md#5 item 3: per-join work under the actor lock; join storm gate M5 (500/s) is the load case. Invalidation must cover stress updates, endpoint counters, and flag changes |
| Cache `fullVersion` comparisons as a precomputed key on `Bridge` so version filtering is an integer/`&str` compare | Trivial but free; avoids string building (`version-releaseId`) per candidate per join | low | docs/10 §5 item 1: per-join allocations; `fullVersion` concatenates on every call (Bridge.kt:308-310) |

Checklist items 1-2, 4: no data path, no syscalls. Item 5: at 10x scale (hundreds of bridges), the per-join sort is the first cost; the event fan-out stays small. No S1-S9 technique applies.

## Tests and fixtures

Port `BridgeSelectorTest.kt` (add/remove/health transitions, selection filters) and `BridgePinTest.kt` (version pinning). Fixture `brewery-presence/` shared with the Bridge record drives `addJvbAddress` inputs.

## Open questions

1. Whether `LoadRedistributor` depends on event ordering relative to `selectBridge` calls. Resolve when porting jicofo/jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt. Currently unverified. resolved: the LoadRedistributor record is in the corpus (STATE.md batch 92) — event-ordering dependence is documented there
