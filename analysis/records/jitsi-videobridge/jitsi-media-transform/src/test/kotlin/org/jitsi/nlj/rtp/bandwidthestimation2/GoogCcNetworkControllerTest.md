---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt
lang: kt
loc: 291
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, RTCP, remb]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
---

## Purpose

Integration tests of the assembled `GoogCcNetworkController`. Port of WebRTC `goog_cc_network_control_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkControllerTest.kt:36-41). Only scenarios that need no network simulator are included.

## In the system

Acceptance check named in the GoogCcNetworkController.kt, GoogCcFactory.kt, and NetworkController.kt records' `tests_to_port`. `NetworkControllerTextFixture` builds the controller from `GoogCcNetworkControllerFactory` with a 60 kbps starting rate, 0 min, 300 kbps max (GoogCcNetworkControllerTest.kt:116-147); port this fixture as a Rust helper.

## Behavior notes

1. First process interval after network-available emits target rate = 60 kbps, pacer rate = 2.5x target, and two probe clusters at 3x and 5x the starting rate (GoogCcNetworkControllerTest.kt:151-168, 43-45).
2. A `RemoteBitrateReport` moves the target to 2x or back to 1x on the next 25 ms process interval; pacer follows at 2.5x (GoogCcNetworkControllerTest.kt:170-193).
3. Route change to 200000 bps applies it immediately with two new probe clusters; dropping the start rate resets to the 5 kbps default min (GoogCcNetworkControllerTest.kt:195-216).
4. `packetTransmissionAndFeedbackBlock` loops send -> feedback -> 50 ms process with a per-packet delay buildup; 6 s at zero delay then 6 s at 50 ms/packet must lower the target rate (GoogCcNetworkControllerTest.kt:78-112, 269-289).

## Rust design

Port as `crates/bridge::bwe::goog_cc_network_controller::tests`. The `Ref<Instant>` cursor becomes `&mut Instant`; `packetTransmissionAndFeedbackBlock` is a free function over `&mut dyn NetworkController`. Assertions read `NetworkControlUpdate` fields directly.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::goog_cc_network_controller::tests`. Vectors to keep: `kInitialBitrateKbps = 60`, `kDefaultPacingRate = 2.5`, probe multipliers 3/5 (initial) and 6/12 (route change with min 0, max 20x), event time 123456 ms, 1000-byte payload, 50 ms tick. No wire fixtures.

## Open questions

none
