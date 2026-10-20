---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt
lang: kt
loc: 38
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
---

## Purpose

Five config properties that select and bound the bandwidth estimator: the engine enum (classic Google CC versus GoogCC2) and the initial/minimum/maximum bitrates. Also declares the `BandwidthEstimatorEngine` enum. This is the single switch that implements the engine-selection rule of docs/02-media-plane.md:164.

## In the system

`RtpSenderImpl` branches on `BandwidthEstimatorConfig.engine` to construct either `ClassicTransportCcEngine(GoogleCcEstimator(...))` or `GoogCcTransportCcEngine(...)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:121-132). The GoogCC2 engine reads `initBw`/`maxBw`/`minBw` for its startup constraints (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:67-69). `GoogleCcEstimator` reads all three and re-reads them on `reset()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:37, 40, 45, 124-126). Downstream defaults key off the engine: `BitrateCalculator` picks rate-tracker window and bucket per engine (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:234-252), and jicofo-side `BitrateControllerConfig` picks the initial ignore-BWE period per engine (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt:126-128). Defaults ship in the module's `reference.conf` (see fact 5).

## Behavior notes

1. `engine` reads `jmt.bwe.estimator.engine` and converts the string with enum `valueOf`, so any other string fails configuration loading (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt:9-12, 35-38). The enum has exactly `GoogleCc` and `GoogleCc2`.
2. `initBw` reads `jmt.bwe.estimator.initial-bw` and parses it with `Bandwidth.fromString` (BandwidthEstimatorConfig.kt:14-17; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt:86).
3. `minBw` and `maxBw` read `jmt.bwe.estimator.min-bw`/`max-bw`, with the legacy keys `jmt.bwe.google-cc.min-bw`/`max-bw` retained but soft-deprecated (BandwidthEstimatorConfig.kt:19-31). The exact precedence between a set legacy key and a set new key is jitsi-metaconfig behavior; unverified here.
4. All five properties are `by config` delegates resolved lazily on first read (BandwidthEstimatorConfig.kt:9-31).
5. Shipped defaults: `engine = GoogleCc2`, `initial-bw = 2500 kbps`, `min-bw = 30 kbps`, `max-bw = 20 mbps` (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:6-10).

## Rust design

An `EstimatorEngineConfig` struct loaded once at bridge startup from the deployment config file: `engine: Engine` (`enum Engine { GoogleCc, GoogleCc2 }`) and `init_bw`, `min_bw`, `max_bw: Bandwidth`. Parse bandwidth strings with the same parser ported from `Bandwidth.kt:86` (it accepts forms like `2500 kbps` and `20 mbps`, reference.conf:8-10). Keep the two legacy key names as accepted aliases that log a deprecation warning, matching fact 3. Keep the default engine `GoogleCc2` so a default deployment behaves like upstream (docs/02-media-plane.md:164). Invalid engine strings fail startup, matching fact 1. No per-packet code touches this struct.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1)-(4) zero: config is read once at startup; nothing here runs per packet, per message, or per syscall. (5) at 10x scale nothing changes. (6) none applies; this is startup-time configuration.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | startup-only configuration; no hot-path cost exists to remove (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file; grep of the test tree shows its consumers' tests (`BandwidthEstimationTest`, `TransportCcEngineTest`) run against default config. Add a Rust test at port time that parses a config with the legacy `jmt.bwe.google-cc.min-bw` key and asserts the alias and deprecation warning. No fixtures needed.

## Open questions

- Metaconfig precedence when both the legacy and the new min/max key are set (fact 3). Resolve by reading jitsi-metaconfig `softDeprecated` semantics or a small config experiment; the Rust port must pick the same winner.
