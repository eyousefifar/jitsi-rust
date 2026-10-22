---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributor.kt
lang: kt
loc: 273
kind: source
priority: 2
target: focus
subsystem: control.bridgeload
status: done
decision: port
risk: medium
requirements: [R-fc-005, R-fc-006]
touchpoints: ["REST /move-endpoints"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/bridgeload/LoadRedistributorTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
---

## Purpose

Two jobs in one class (LoadRedistributor.kt:36-43): an external API (`moveEndpoint`, `moveEndpoints`, `moveFraction`) exposed over HTTP, and an optional periodic loop that moves endpoints off stressed bridges, driven by `BridgeConfig.config.loadRedistribution`.

## In the system

Constructed by `JicofoServices` with the `FocusManager` (as `ConferenceStore`) and the `BridgeSelector` (JicofoServices.kt:89). The ktor `Application` calls the three move functions from its `/move-endpoints` routes (Application.kt:205-242). The actual endpoint moves happen in `JitsiMeetConferenceImpl.moveEndpoint`/`moveEndpoints` (JitsiMeetConferenceImpl.java:1957, 1979).

## Behavior notes

1. The automatic loop runs at `loadRedistribution.interval` on the shared scheduled pool, only if enabled; `shutdown` cancels with interrupt and clears the timeout map (LoadRedistributor.kt:47-63).
2. The loop skips entirely when no non-overloaded bridge exists (LoadRedistributor.kt:70-73), prunes expired timeouts (92-95), then handles every bridge not in timeout (76).
3. A bridge whose `correctedStress` reaches `stressThreshold` is put into timeout immediately and loses `loadRedistribution.endpoints` endpoints (LoadRedistributor.kt:82-90). The timeout map entry has no TTL read anywhere in this class; `cleanupTimeouts` removes entries older than `loadRedistribution.timeout` (92-95).
4. `moveEndpoint` validates params, optionally resolves the bridge, and moves one endpoint through the conference; failure returns `MoveResult(0, 0)` rather than throwing (LoadRedistributor.kt:101-125).
5. `moveEndpoints` orders the bridge's conferences by participant count descending, selects greedily (see 8), and moves (LoadRedistributor.kt:138-160). `moveFraction` scales `fraction * totalEndpoints` and rounds (171-185).
6. `getBridge` accepts a bare resource (matched as `breweryJid/resource`) or a full JID (LoadRedistributor.kt:196-211).
7. The conferences list comes from `conferenceStore.getAllConferences()` filtered by `conference.bridges[this]?.participantCount`, sorted descending (LoadRedistributor.kt:213-215).
8. `select` is greedy in list order: `m={a:1,b:3,c:3}` with n=6 gives `{a:1,b:3,c:2}`; entries with count 0 are still put in the map (LoadRedistributor.kt:255-267).
9. Metrics: one counter `load_redistributor_endpoints_moved` for automatic moves; per-bridge `bridge.endpointsMoved` (LoadRedistributor.kt:87-88, 230-235).
10. Exceptions are a sealed `MoveFailedException` family; the ktor layer maps them to HTTP (LoadRedistributor.kt:269-273).

## Rust design

`LoadRedistributor` actor in `crates/focus`: an interval task (`tokio::time::interval`) plus request handlers, all sharing a `Mutex<HashMap<BridgeId, Instant>>` timeout map. Reuse the `BridgeSelector` snapshot API. Keep `select` as a pure generic function with the doc-comment examples as unit tests. `MoveResult` and the error enum port as-is; axum maps them to HTTP in the Application record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Snapshot the conference list once per redistribution pass instead of per-bridge `getAllConferences()` scans | O(n) instead of O(bridges x conferences) per pass | low | Upstream rescans all conferences for every bridge in the same tick (LoadRedistributor.kt:76, 213-215); at 10x conference count this is the first thing to break. |

## Tests and fixtures

No upstream test class for this file. Port the `select` doc examples (LoadRedistributor.kt:246-251) as unit tests; add an integration test driving `moveEndpoints` against a fake `ConferenceStore`.

## Open questions

- `BridgeConfig.loadRedistribution` default values (interval, stressThreshold, timeout, endpoints) are defined in BridgeConfig.kt; take them from the BridgeConfig record.
