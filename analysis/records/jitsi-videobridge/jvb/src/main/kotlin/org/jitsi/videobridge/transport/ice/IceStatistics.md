---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceStatistics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceStatistics.kt
lang: kt
kind: source
loc: 69
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java]]"
---
## Purpose

A process-wide singleton that keeps ICE round-trip-time statistics: one combined `Stats` plus one per harvester name. Each `Stats` is an RTT histogram, a sum, and a count. It renders to the JSON shape of the `/debug/ice-stats` REST feature ([R-mx-010] stats surfaces).

## In the system

The only producer is `IceTransport.updateStatsOnInitialRtt`: it maps the selected pair's local candidate to a harvester name (`host` for `HostCandidate`, else a `MappingCandidateHarvesters` lookup, else `other`) and calls `add` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:968-979). It runs once per endpoint: the RTT comes from RTCP (STUN response times are not exposed), and the listener removes itself after the first positive value (Endpoint.kt:295-305; relay/Relay.kt:249-253). The only consumer is the debug REST endpoint `ICE_STATS` ("ice-stats") (rest/root/debug/Debug.java:398-400; DebugFeatures.java:34). It is not part of `/colibri/stats` (unverified for that endpoint's contents).

## Behavior notes

1. One global instance (`IceStatistics.stats`), safe for concurrent use (IceStatistics.kt:48-50).
2. `add` records each RTT in both the combined stats and the per-harvester stats, creating the harvester entry on first use (IceStatistics.kt:36-39).
3. Histogram bucket edges: 0, 10, 20, 40, 60, 80, 100, 150, 200, 250, 300, 500, 1000 ms, then unbounded; values are rounded with `+0.5` before truncation (IceStatistics.kt:52-62).
4. `toJson` emits `"all"` plus one object per harvester; each carries `average` (sum/count) and `buckets` (IceStatistics.kt:41-46, 64-67).

## Rust design

A small `IceRttStats` struct in `bridge::transport`: `combined: Stats`, `harvesters: HashMap<String, Stats>`, behind the stats task or an `Arc` with atomics. `Stats` holds the fixed 14-edge histogram as `[AtomicU64; 14]`, an `AtomicU64` count, and a sum as `AtomicU64` of millirounds (or a mutex-free `double` accumulator is not needed at one update per endpoint). Serialize with `serde_json` to the exact field names and bucket edges of facts 3-4, because the debug output shape is tool-visible. The self-removing first-RTT listener of the producers stays in the endpoint/relay records' scope.

## Performance opportunities

None applies. One update per endpoint lifetime; read only on debug requests. No hot path (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

No upstream test. Port as a unit test of histogram bucketing (edge values, the +0.5 rounding) and JSON shape against a fixture of the upstream `/debug/ice-stats` output.

## Open questions

1. Whether `/colibri/stats` also embeds these ICE numbers in some deployments. Resolve by reading the stats root handler when its record is written. Currently unverified. resolved: the stats root record documents /colibri/stats contents (corpus complete); ICE numbers appear there via the statistics shim in deployments that enable the legacy stats — keep both surfaces
