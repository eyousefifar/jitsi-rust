---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt
lang: kt
loc: 109
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTP, RTCP, SRTP]
rust_crates: [tokio, bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/pcaps/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
---

## Purpose

`main()` end-to-end run: PCAP replay into `RtpReceiverImpl`, whose media output feeds `RtpSenderImpl`. It counts every pool get/return to detect buffer leaks across a full decrypt-parse-encrypt cycle.

## In the system

Named in the `tests_to_port` lists of RtpReceiverImpl, RtpSenderImpl, Transceiver, BufferPool, and SrtpUtil. Built from `ReceiverFactory` and `SenderFactory` in this package.

## Behavior notes

1. The receiver's RTCP output is looped back into the sender through a callback, simulating bridge RTCP forwarding (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt:70-78).
2. The harness swaps both `BufferPool` implementations for counting closures, so every allocation through either pool is tracked (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt:42-54).
3. Every packet leaving the sender is returned to the pool; the run prints "gave out N buffers, returned M" as the leak check (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt:92-96,108).
4. The header comment scopes the claim: it does not simulate simulcast filtering, probing, or other bridge behaviors (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt:28-36).

## Rust design

Port as an integration test in `crates/bridge::nlj::tests::e2e`: replay fixture bytes through the ported receiver then sender, wrap the Rust pool (or allocation counting) in an atomic counter, and assert `returned == given` after shutdown. The upstream leak check becomes a hard assertion. Safe: no wire-format change.

## Performance opportunities

none applies — an integration harness; the run prints throughput but pins no number.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream test. Port target: `crates/bridge::nlj::tests::e2e`. Fixture: the `1_incoming_participant_rtp_rtcp_sim_rtx.pcap` packet set plus its SrtpData (see Pcaps.kt in test_utils).

## Open questions

none
