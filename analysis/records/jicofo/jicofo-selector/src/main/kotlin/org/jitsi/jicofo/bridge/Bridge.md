---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt
lang: kt
loc: 390
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: medium
requirements: [R-fc-005, R-fc-006]
touchpoints: ["stats presence (http://jitsi.org/protocol/colibri)"]
rust_crates: [tokio, prometheus]
perf_items: 2
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt"
fixtures_needed: ["brewery-presence/"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Util.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeReleaseTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/BridgeTest.kt]]"
---
## Purpose

`Bridge` is the focus-side state for one jitsi-videobridge: load, health, region, version, relay id, graceful-shutdown/drain flags, and endpoint counters (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt:36-53). It parses brewery presence stats and defines the load ordering used by every selection strategy.

## In the system

Only `BridgeSelector.addJvbAddress` constructs it, on first presence from a bridge JID (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt:95-103). The selector sorts bridges through `compareTo` (BridgeSelector.kt:182). `JvbDoctor`'s presence mode reads `isHealthy` and `timeSinceLastPresence` (JvbDoctor.java:366-367). `ColibriV2SessionManager` counts endpoints via `endpointAdded`/`endpointsRemoved` and reads `relayId`, `region`, `fullVersion` (ColibriV2SessionManager.kt:198, 223, 330, 606-622). Stats arrive from the brewery MUC through [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMucDetector.kt]] (docs/03-control-plane.md#3 step 5; docs/02-media-plane.md#8 brewery note at line 212).

## Behavior notes

1. `setStats` updates `lastPresenceReceived`, then parses stats keys: `stress_level`, `average_participant_stress`, `shutdown-in-progress` (sets graceful shutdown), `shutting_down`, `drain`, `version`, `release`, `region`, `relay-id`, `healthy`. Absent keys keep old values (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt:180-233). Key names come from `ColibriStatsExtension` (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java:192-429).
2. With presence health checks enabled but no `healthy` key in presence, health checks for that bridge are effectively disabled; upstream logs a warning (Bridge.kt:224-232).
3. `isDraining` defaults to true, so a new bridge is never selected before its first presence reports the real drain state (Bridge.kt:131-133).
4. `isOperational` getter returns false until `failure-reset-threshold` (default 1 minute) has passed since the last failure; the setter records `failureInstant` on any set to false (Bridge.kt:95-113; reference.conf:38). This makes failure sticky to filter intermittent failures.
5. `correctedStress` = `lastReportedStressLevel` + max(0, recently added endpoints) x `average-participant-stress` (default 0.01). Values above 1 are allowed so sorting still works. When `failingIce`, stress is forced to at least `stress-threshold + 0.01` (default threshold 0.8) (Bridge.kt:326-334; reference.conf:27, 33).
6. Recently added endpoints come from a `RateTracker` over `participant-rampup-interval` (default 20 s) with 100 ms buckets. Removals are not subtracted; this models the ramp-up load of added endpoints (Bridge.kt:55-60, 304-306; reference.conf:31).
7. `endpointAdded` increments the endpoint counter and sets the `bridge_endpoints` gauge; `endpointsRemoved` decrements it and resets to 0 with an error log if it goes negative; `markRemoved` unregisters all per-bridge gauges once (Bridge.kt:245-276).
8. `endpointRequestedRestart` feeds a `RateTracker` over `ice-failure-detection.interval` (default 2 minutes). When enabled, endpoints >= `min-endpoints` (30) and restart count > endpoints x `threshold` (0.1), the bridge enters `failingIce` for at least `timeout` (10 minutes) (Bridge.kt:283-302, 159-161; reference.conf:96-107).
9. Ordering (`compare`): priority 1 = operational and not in graceful shutdown, 2 = operational and in graceful shutdown, 3 = non-operational; ties break by `correctedStress` ascending (Bridge.kt:359-389). The class carries an upstream TODO that the comparator is not properly reflexive (Bridge.kt:42).
10. `fullVersion` is `version-releaseId` when both are known, else `version`; it drives version pinning in `selectBridge` (Bridge.kt:308-310; BridgeSelector.kt:172-178, 196-202).
11. `debugState` exposes all state as a JSON object for jicofo's debug endpoint (Bridge.kt:340-357).

## Rust design

`Bridge` struct owned by the selector actor; shared externally as `Arc<Bridge>` or as a snapshot handle. Fields: `jid`, `endpoints: AtomicI64` (kept atomic because the Colibri2 manager increments it outside the selector lock, ColibriV2SessionManager.kt:644), stress/health/flags behind the actor's single mutex, plus two fixed-window rate counters (ring of per-100 ms buckets) replacing `RateTracker`. `Instant` replaces `Instant.MIN` with `Option<Instant>` for failure time, keeping the "null means never" note (Bridge.kt:136-140).

`set_stats` takes a typed `ColibriStats` struct parsed once from the presence extension by the brewery layer; `Bridge` stores scalars only. Ordering: implement `Ord` from the same three-level priority plus corrected stress; keep total ordering so a sort is deterministic. Metrics registered with `prometheus` through the shared metrics container (see [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeMetrics.kt]] record). Clock injection stays for tests.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache `corrected_stress` on stats update / bucket tick instead of recomputing inside every comparison during the per-selection sort | O(n log n) rate-tracker reads per selection become O(n) cached reads | low | docs/10-performance-playbook.md#5 item 3: per-item work inside a lock-held sort; selection runs on every join (gate M5 join storm 500/s) |
| Snapshot the sorted bridge list only when bridge state changes (stats arrival, counter tick) rather than copying + sorting on every `selectBridge` call | Removes list copy + sort per join | medium | docs/10 §5 item 3 and 5; correctness requires invalidation on every input that changes ordering (stress, endpoints, flags) |

Checklist items 1-2, 4: no per-packet or per-message data path here; presence stats arrive every 5-10 s per bridge. Item 5: at 10x scale the per-selection sort stays cheap (bridges count in tens); the rate counters are the only shared mutable state. No S1-S9 technique applies; this is control plane.

## Tests and fixtures

Port `BridgeTest.kt` (operational stickiness, stress correction, counters) and `BridgeReleaseTest.kt` (version/release handling and ordering). Fixture `brewery-presence/`: one `stats` presence extension with `stress_level`, `region`, `relay-id`, `version`, `release`, `drain`, `healthy` keys, to pin `setStats` parsing.

## Open questions

1. `RateTracker` bucket semantics (accumulated count exact windowing) live in jitsi-utils, outside this repo. Resolve against reference/jitsi-videobridge or libjitsi sources when porting the counter; the Rust counter must reproduce `getAccumulatedCount` exactly. Currently unverified. blocked: jitsi-utils RateTracker is not cloned under reference/
