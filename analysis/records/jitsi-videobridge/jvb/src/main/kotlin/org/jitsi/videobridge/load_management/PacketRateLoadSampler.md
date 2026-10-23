---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt
lang: kt
loc: 42
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---
## Purpose

Samples total bridge RTP packet rate (in plus out, endpoints plus relays) and feeds a
`PacketRateMeasurement` to its callback. The `packet-rate` load-measurement source.

## In the system

Built and scheduled by `PacketRateLoadManager` every 10 s
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:178-185).

## Behavior notes

1. Per local endpoint it adds `rtpReceiverStats.packetStreamStats.packetRate` and
   `outgoingPacketStreamStats.packetRate` from the transceiver stats
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt:28-34).
2. Per relay it adds `incomingPacketRate` and `outgoingPacketRate` (PacketRateLoadSampler.kt:35-38).
3. The unit is packets per second, matching the configured pps thresholds
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt:45-56).

## Rust design

Port as a function over the bridge's conference registry reading per-endpoint and
per-relay packet-rate counters (atomics, no locks) on the load-manager tick task.

## Performance opportunities

none applies — a stats walk every 10 s, off the packet path; O(endpoints) is trivial at
that frequency even at 10x scale.

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: covered by the ported
load-manager tests, which inject measurements.

## Open questions

- none
