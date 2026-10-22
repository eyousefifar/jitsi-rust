---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeControllerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeControllerTest.kt
lang: kt
loc: 1007
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
---

## Purpose

Unit tests of `ProbeController`. Port of WebRTC `probe_controller_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeControllerTest.kt:48-53). About 40 scenarios pin when probes are emitted, at what rates, and when they are suppressed.

## In the system

Acceptance check named in the ProbeController.kt record's `tests_to_port`. `ProbeControllerFixture` couples a `FakeClock` set to epoch-milli 100000 with `createController` and `advanceTime` (ProbeControllerTest.kt:58-70); port as a Rust harness holding `Instant` and `ProbeController`.

## Behavior notes

1. Initial probing: after `setBitrates(min, start, max)` at least two clusters are emitted at 2x and 3x the start rate (300 bps), each 15 ms with 5 packets; `ProbeControllerConfig` overrides to 123 ms / 2 packets (ProbeControllerTest.kt:65-110).
2. Rate-factor and cap rules: a zero initial rate factor yields one cluster; raising max bitrate probes exactly to `max + delta`; probing on allocated-bitrate increase happens only in ALR and is capped by current BWE (ProbeControllerTest.kt:125-268).
3. ALR-based re-probing: `requestProbe` works in ALR or within `kAlrEndedTimeout = 3 s` of ALR end and within `kBitrateDropTimeout = 5 s` of the drop; periodic ALR probes fire every `kAlrProbeInterval = 5 s` (ProbeControllerTest.kt:463-641).
4. Transport-writability and loss-based state: no probes while the transport is down; ALR probes are limited, skipped, or withheld depending on whether the loss-based BWE is limited, increasing, or decreasing (ProbeControllerTest.kt:642-668, 788-960).

## Rust design

Port as `crates/bridge::bwe::probe_controller::tests`. Each scenario is: build controller, feed events, assert the returned `ProbeClusterConfig` list sizes and `targetDataRate` values. Time advancing is a plain `Instant += Duration`; no async needed.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::probe_controller::tests`. Vectors to keep: `kMinBitrate = 100 bps`, `kStartBitrate = 300 bps`, `kMaxBitrate = 10000 bps`, `kMbpsMultiplier = 1000 kbps`, `kExponentialProbingTimeout = 5 s`, `kAlrProbeInterval = 5 s`, `kAlrEndedTimeout = 3 s`, `kBitrateDropTimeout = 5 s`, clock start 100000 ms, default cluster 15 ms / 5 packets (ProbeControllerTest.kt:41-52, 84-92). No wire fixtures.

## Open questions

none
