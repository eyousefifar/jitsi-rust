---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt
lang: kt
loc: 85
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]"
---

## Purpose

Debug fault injection. Drops packets randomly (uniform rate) or in periodic bursts, so loss-dependent machinery (NACK, RTX, bandwidth estimation, RED recovery) can be exercised in tests without a lossy network. Pure test tooling; in production both pipelines gate it at construction time on a runtime config condition.

## In the system

Both pipelines add it conditionally: `node(PacketLossNode(packetLossConfig), condition = { packetLossConfig.enabled })` — receive side right after the SRTP/SRTCP demux, send side just before the output termination (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:216; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:186). The config keys derive from `jmt.debug.packet-loss.incoming` / `.outgoing` bases (RtpReceiverImpl.kt:170 shows the incoming config creation; PacketLossNode.kt:70-82). The upstream receive-pipeline record already flags it as a possible drop candidate ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]], Open questions).

## Behavior notes

1. It is a `FilterNode`: `accept` decides pass or drop; drops go through `packetDiscarded`, which returns the buffer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt:28-34; Node.kt:283-286).
2. `accept = acceptBurst() && random.nextDouble() >= uniformRate`: every packet draws one random double, plus the burst state machine (PacketLossNode.kt:34).
3. Burst machine: every `burstInterval`-th packet starts a burst of `burstSize` forced drops; bursts are enabled only when both sizes are positive (PacketLossNode.kt:36-54, 81).
4. `PacketLossConfig.enabled = burstEnabled || uniformRate > 0` gates pipeline inclusion (fact in system) (PacketLossNode.kt:82).
5. Stats expose configured rates plus the measured `actual_drop_rate` ratio, in both node stats and the per-class aggregate (PacketLossNode.kt:58-67).
6. The RNG is seeded from wall-clock time, so runs are not reproducible unless the seed is injectable (PacketLossNode.kt:29).

## Rust design

Port as a test-support filter stage behind a cfg/feature or a config-gated inclusion, using the same `filter_stage` adapter (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). Two changes, both safe: take a `&mut impl Rng` (or a seed parameter) instead of wall-clock seeding, so tests are reproducible (fact 6); keep the exact burst arithmetic (facts 2-3) because tests will assert drop counts over intervals. Production builds exclude the stage exactly as upstream's `condition` does (R-mx-006: zero cost on the hot path when disabled).

## Performance opportunities

None applies in production: the stage is absent unless debug config enables it (docs/10-performance-playbook.md#5: the only per-packet cost — one RNG draw — is test-only). When enabled, cost is one `f64` draw per packet, which is the tool's purpose.

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt`: it feeds packets through a `PacketLossNode` with a configured config and asserts drop behavior (PacketLossTest.kt:24-42). Use a fixed seed in the Rust port and assert statistical bounds rather than exact counts for the uniform case; the burst case is deterministic. No fixtures needed.

## Open questions

none
