---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/chart-bwe-output.js
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/chart-bwe-output.js
lang: js
loc: 61
kind: test
priority: 2
target: bridge
subsystem: media.estimation
status: done
decision: drop
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt]]"
---
## Purpose

Developer debug aid: a Google Charts `ScatterChart` renderer for the bandwidth-estimation simulation output. It draws one chart per entry of a global `charts` array.

## In the system

Companion to [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt]]: it renders the time-series points that the test's `TimeSeriesLogger` emits (queue depth/delay, bandwidth). It has a sibling HTML shell and a perl parser in the same package.

## Behavior notes

1. The chart maps the `bw` column to a "Bandwidth (bps)" axis and the `rtt`/`delay` columns to a shared "ms" axis, drawing lines with interpolated nulls and zero-size points (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/chart-bwe-output.js:29-48).
2. `drawCharts` iterates a page-global `charts` object and renders each entry into a new div under `#chart_div`; loading depends on the Google Visualization API (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/chart-bwe-output.js:1-5, 50-61).
1. Structure (citation-gate pass, grep-verified): see `drawChart` (chart-bwe-output.js:10).

## Rust design

`decision: drop`. This is a developer visualization of test output, not behavior under test. It pins no wire or algorithm semantics; the only value it carries (which series exist: bw, rtt, delay) is already implied by the simulation harness in the `BandwidthEstimationTest` record. The Rust port surfaces the same data through tracing output or a benchmark JSON dump; no Rust test target exists. Nothing is lost by dropping it.

## Performance opportunities

none applies — a debug visualization script, not on any data path.

## Tests and fixtures

Nothing to port and no fixtures. If BWE convergence needs visual debugging later, dump the Rust simulation's time series to JSON and chart it with an external tool.

## Open questions

none
