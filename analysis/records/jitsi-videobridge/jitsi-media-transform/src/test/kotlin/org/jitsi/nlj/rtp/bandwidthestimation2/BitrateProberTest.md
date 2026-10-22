---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProberTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProberTest.kt
lang: kt
loc: 509
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc, RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
---

## Purpose

Unit tests of `BitrateProber`. Port of WebRTC `bitrate_prober_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProberTest.kt:35-38). Fourteen tests pin cluster lifecycle, probe sizing, and pacing accuracy.

## In the system

Acceptance check named in the BitrateProber.kt record's `tests_to_port`. All tests drive the prober through `createProbeCluster` / `onIncomingPacket` / `nextProbeTime` / `probeSent` against `Instant.EPOCH` and a plain `Instant` cursor (BitrateProberTest.kt:43-119), so the Rust port needs no clock abstraction.

## Behavior notes

1. Two queued 900/1800 kbps clusters (15 ms duration, 5 packets, 2 ms min delta) start only after an incoming packet; each cluster's real probe rate lands within 10 percent of target and spans at least `kMinProbeDuration` = 15 ms (BitrateProberTest.kt:52-115).
2. Sentinel times: no probing reports `Instant.MAX` for `nextProbeTime`; a ready cluster reports `Instant.MIN` so the first probe goes immediately (BitrateProberTest.kt:50, 85, 117).
3. Config-gated behavior: `maxProbeDelay = 3 ms` discards overdue probes but keeps reporting the wanted time; the default minimum packet size blocks probing of a 100-byte packet, `minPacketSize = 0` enables a 10-byte one; `minProbeDelta` overrides the recommended probe size (BitrateProberTest.kt:147-184, 231-318).
4. Termination invariants: pending clusters are capped (a 6th+ cluster replaces older ones, drain finishes within 1 s); a 1 Gbps probe cluster of 1000-byte packets still terminates; clusters idle past the 5 s timeout are dropped (BitrateProberTest.kt:186-463).

## Rust design

Port as `crates/bridge::bwe::bitrate_prober::tests`. Map `ProbeClusterConfig` fields 1:1; the `(dataSize).per(duration)` rate assertion becomes `data_size / duration` on the port's `Bandwidth` type. Each test is a small state machine over `Instant`; keep them table-driven where they loop.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::bitrate_prober::tests`. Vectors to keep: cluster configs (900/1800/10000/1000000/300/30 kbps, 15 ms, 5 packets), probe sizes 10/20/100/1000 bytes, the 10 percent rate tolerance, 3 ms max probe delay, 5 s cluster timeout, and 1 s drain bound. No fixtures.

## Open questions

none
