---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt
lang: kt
loc: 67
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/pcaps/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/SenderFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

Throughput harness for the sender side: replays an already-decrypted outgoing PCAP into N `RtpSenderImpl` instances (SRTP encrypt path) and prints wall time plus node stats.

## In the system

Standalone `main()`; listed in the `tests_to_port` of `RtpSenderImpl`. Uses `SenderFactory` and `PcapPacketProducer`.

## Behavior notes

1. Each replayed packet is parsed before dispatch: `looksLikeRtp()` routes to `RtpPacket`, everything else to `RtcpPacket.parse` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt:50-56).
2. Each sender receives a clone of the parsed `PacketInfo` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt:55).
3. Timing wraps the whole producer run including replay pacing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpSenderHarness.kt:58-61).

## Rust design

Port as an `#[ignore]`d throughput test in `crates/bridge::nlj::tests::sender_harness`. The RTP-or-RTCP sniff belongs in the shared test support module. Safe: measurement-only.

## Performance opportunities

none applies — the file exists to measure, not to be optimized.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::tests::sender_harness`. Fixture: `capture_1_incoming_participant_1_rtp_and_rtcp_decrypted_2.pcap` packet set with its SrtpData.

## Open questions

none
