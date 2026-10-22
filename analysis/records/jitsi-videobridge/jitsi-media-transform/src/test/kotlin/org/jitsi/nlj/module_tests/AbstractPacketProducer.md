---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt
lang: kt
loc: 88
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tokio, bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/pcaps/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/PacketProducer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt]]"
---

## Purpose

Fan-out base plus `PcapPacketProducer`, which replays a PCAP file at its captured arrival rate so the harnesses push realistic media through a receiver or sender.

## In the system

Base of the module-test harness family. Consumers: EndToEndHarness, RtpReceiverHarness, RtpSenderHarness, RtpReceiverNoNewBufferTest (all in this package), each calling `producer.run()` after `subscribe`.

## Behavior notes

1. `subscribe` appends handlers; `onPacket` invokes every handler synchronously in order (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt:26-34).
2. Each packet is copied into a fresh 1500-byte array so downstream code has room to grow; UDP payload is used directly (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt:48-61).
3. Loopback captures carry a 32-byte null Ethernet prefix, which the producer strips by hand before parsing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt:56-60).
4. Replay paces against microsecond wall clock: it sleeps until each packet's captured offset since the first arrival (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt:67-86).

## Rust design

Port in `crates/bridge::nlj::test_support`. Keep the 1500-byte grow-room rule: each packet is a `Vec<u8>` of capacity 1500. Replace `io.pkts` with pre-extracted fixture bytes under `fixtures/rtp/pcaps/` (parse offline once) plus `tokio::time::sleep_until` for pacing. Safe: harness-only, wire bytes unchanged.

## Performance opportunities

none applies — a test replay harness; it is deliberately not optimized.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::test_support::pcap_producer::tests`. Fixture needed: packet list + inter-arrival deltas extracted from `pcaps/1_incoming_participant_rtp_rtcp_sim_rtx.pcap`.

## Open questions

none
