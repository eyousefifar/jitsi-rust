---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt
lang: kt
loc: 149
kind: source
priority: 1
target: focus
subsystem: control.metrics
status: done
decision: port
risk: low
requirements: [R-fc-010]
touchpoints: []
rust_crates: [metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
---
## Purpose

Static registry of all conference-level metrics: names, types, labels, and help strings (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt:25-148). The metric names are the wire-facing stats surface exported over HTTP `/stats` and scraped by ops tooling, so the strings are the compatibility contract.

## In the system

Metrics are incremented from three places: `FocusManager` (conference and participant gauges, FocusManager.kt:147-165, 260-298), `JitsiMeetConferenceImpl` (participants, ICE failures, moves; JitsiMeetConferenceImpl.java:1171-1209, 3172, 3206-3221), and `ClientRequirementsHandler` (feature gates, ClientRequirementsHandler.kt:95, 111-115, 144, 149). FocusManager also re-exports them into the `/stats` JSON (FocusManager.kt:285-298).

## Behavior notes

1. Counters (monotonic): `conferences_created`, `participants`, `participants_no_start_muted_rmd`, `participants_rejected_missing_features`, `participants_features_not_discovered`, `participants_moved`, `bridges_removed`, `participants_ice_failed`, `participants_restart_requested` (ConferenceMetrics.kt:28-105).
2. Labeled counters: `participants_missing_features{feature,level}` (lines 58-62) and `client_requirements_notifications{transport}` (lines 77-81).
3. Gauges: `largest_conference`, `participants_current`, `visitors_current`, `conferences` (health-check conferences excluded, lines 108-129), `conferences_with_visitors`, `participants_pairs` (sum of n*(n-1), lines 144-147).
4. Duration accumulators are double gauges: `conferences_seconds`, `endpoint_seconds` (lines 34-43); they are set on conference end, not ticked.
5. `conferenceSizes` is a raw `ConferenceSizeBuckets` histogram, flagged with an upstream TODO to convert to a `Metric` (lines 137-141). FocusManager swaps the whole object on update (FocusManager.kt:262).
6. Registration goes through the global `JicofoMetricsContainer` at class-load time (line 22, 25-148).

## Rust design

One `ConferenceMetrics` struct of `metrics` crate handles created once at focus startup and passed (or held in `OnceLock`) where needed. Counter and gauge names, label names, and help strings copy verbatim from this file; they feed `/stats` (R-fc-010). `ConferenceSizeBuckets` maps to a `metrics` histogram with the same bucket edges (port the bucket table from `jitsi-utils` ConferenceSizeBuckets; unverified edges this pass). The mutable `conferenceSizes` swap (fact 5) becomes an atomic handle swap or direct histogram recording.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Counter increments are lock-free atomics in the `metrics` crate; nothing runs per packet or per message beyond one atomic add. Checklist items 1-5 do not apply. |

## Tests and fixtures

No dedicated upstream test; metric values appear implicitly in FocusManager/Impl suites. Fixture: one `/stats` JSON snapshot with every name from this file, as the parity check for R-fc-010.

## Open questions

1. The `ConferenceSizeBuckets` bucket edges (in `jitsi-utils`, outside `reference/jicofo`'s recorded scope). Resolve by reading `reference/jitsi-utils` when building the stats fixture. blocked: jitsi-utils (ConferenceSizeBuckets) is not cloned under reference/
