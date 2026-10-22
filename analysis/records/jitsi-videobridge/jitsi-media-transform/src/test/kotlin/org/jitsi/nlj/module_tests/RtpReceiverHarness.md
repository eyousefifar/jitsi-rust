---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt
lang: kt
loc: 77
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/pcaps/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
---

## Purpose

Throughput harness: feeds one PCAP into N receivers sharing an executor and prints total wall time plus each receiver's node stats. Its header says it answers how many threads N receivers need at a given input rate.

## In the system

Standalone `main()`; uses `ReceiverFactory` and `PcapPacketProducer` from this package.

## Behavior notes

1. Every receiver gets a clone of each `PacketInfo`, so the producer's single parse fans out to N independent pipelines (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt:62-66).
2. Timing is one `measureTimeMillis` around the full producer run, including replay pacing sleeps (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt:68-71).
3. Receivers run `Level.ALL` stdout logging, so the harness can be made verbose per run (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverHarness.kt:50-58).

## Rust design

Port as an `#[ignore]`d throughput test or criterion benchmark in `crates/bridge::nlj::tests::receiver_harness`, parameterized by receiver count. Rust makes the N-way fan-out cheap with `Bytes::clone` handles instead of deep copies. Safe: measurement-only.

## Performance opportunities

none applies — the file exists to measure, not to be optimized.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::tests::receiver_harness`. Fixture: the shared PCAP packet set.

## Open questions

none
