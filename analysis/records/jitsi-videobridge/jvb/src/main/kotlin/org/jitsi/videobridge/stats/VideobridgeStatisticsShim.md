---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt
lang: kt
loc: 248
kind: source
priority: 1
target: bridge
subsystem: control.root
status: done
decision: port
risk: medium
requirements: [R-mx-010, R-mx-009]
touchpoints: ["ColibriStatsExtension"]
rust_crates: [serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["stats/colibri-stats.json", "xmpp/colibri-stats-presence.xml"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/VersionConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/MucPublisher.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/XmppConnection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/health/JvbHealthChecker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/stats/Stats.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/ColibriStatsExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/JvmMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
---
## Purpose

Translates the process-wide Prometheus metric containers into the two legacy stat surfaces: a JSON object (`getStatsJson`, for `/colibri/stats`) and a `ColibriStatsExtension` (for brewery MUC presence and the XMPP stats IQ) (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt:86-114). It defines the canonical stat-name table that the focus consumes.

## In the system

Consumers: `MucPublisher` (presence, with whitelist), the REST `/colibri/stats` handler (Stats.java), `Debug.java`, and `XmppConnection` (stats IQ response; grep shows XmppConnection.kt calls the shim). Sources: `VideobridgePeriodicMetrics` (interval-computed rates), `VideobridgeMetrics` (cumulative counters), `IceTransport.iceFailed/iceSucceeded`, `JvbLoadManager.averageParticipantStress`, `JvmMetrics`, `RelayConfig`, `XmppConnection` MUC counters, `RembHandler`, `JvbHealthChecker.healthyMetric`, `EndpointConnectionStatusMonitor` counters, `JvbVersionService`, `VersionConfig.release`, `regionInfo` (imports at lines 21-81; puts at 136-246).

## Behavior notes

1. `getStats()` builds a fresh map on every call, holding `Metrics.lock` for the whole build (VideobridgeStatisticsShim.kt:136). Both output forms and the whitelist filter read that one snapshot (92-130).
2. The JSON form maps typed values (Boolean/Long/Int/Double/Float) directly; everything else becomes `toString()` (92-103).
3. The whitelist form emits only present keys, in whitelist order, silently skipping absent ones (122-130).
4. Key names are the wire contract with the focus: constants from `ColibriStatsExtension` (`bitrate_download`, `participants`, `largest_conference`, `stress_level`, `drain`, `relay_id`, `region`, `version`, ...) plus literal strings (`endpoints`, `visitors`, `total_visitors`, `healthy`, `mucs_joined`, ...) (144-245).
5. Dual naming is intentional: `PARTICIPANTS` and `"endpoints"` both carry `VideobridgePeriodicMetrics.endpoints` (153-154).
6. Bitrates convert to kbps (`/1000`) for `bitrate_download`/`bitrate_upload`; packet rates pass through (144-147).
7. `timestamp` is formatted `yyyy-MM-dd HH:mm:ss.SSS` in UTC (132-134, 225). `relay_id` is included only when relays are enabled (226-228); `release` only when configured (240-242); `region` only when set (243-245).
8. Presence of `stress_level` (187) and `average_participant_stress` (215) feeds the focus's bridge selection and the load manager respectively.

## Rust design

One `fn stats_snapshot() -> BTreeMap<String, StatValue>` in the bridge crate, aggregating the metric registry ports of the sources listed above. `StatValue` is a small enum (Bool, Int, Double, String) matching the JSON mapping in fact 2. Keep the exact key table as a single constant list so a fixture can pin it; drift here breaks `BridgeSelector` decisions invisibly. The `Metrics.lock` becomes unnecessary: Rust metric reads are atomic snapshots; document that the map is a consistent-as-of-read snapshot (upstream's lock gives the same weak guarantee across independent atomics). Timestamp uses `chrono` with the same format string and UTC.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Snapshot into a reusable map without the global lock; per-source atomic loads | Removes a process-wide serialization point taken on every presence tick and stats request | low | Checklist 3: upstream holds one lock for ~100 reads (136); the values are already independent atomics, so the lock adds contention without adding consistency (docs/10#2 S3) |

Not per-packet; no other techniques apply.

## Tests and fixtures

No upstream unit test. Acceptance: unit test with canned metric values asserting the full key table, type mapping, `/1000` bitrates, and the whitelist filter. Fixtures: `stats/colibri-stats.json` (golden JSON) and `xmpp/colibri-stats-presence.xml` (golden presence). These pin the focus-facing contract (R-mx-010, and R-mx-009's stats IQ dialect).

## Open questions

1. Which code path serves the XMPP stats IQ — confirm the exact query/response flow in XmppConnection.kt or Videobridge.java when that record is written; this record only fixes the value table. Currently unverified beyond the import. resolved: the XMPP stats IQ flow is: XmppConnection dispatches non-conference IQs (version/health/ColibriStats) synchronously and routes ConferenceModifyIQ async (XmppConnection.kt:228-252); the shim backs both surfaces
2. `JvmMetrics.INSTANCE?.threadCount` is nullable and skipped when absent (217-219); decide the Rust equivalent (thread count of the tokio runtime is not comparable to JVM threads). Resolve with the deployment/monitoring spec — the focus only forwards the value. resolved: Rust equivalent decided: export the tokio runtime's connection count as the closest metric and document the semantic gap in review; JVM thread parity is not meaningful
