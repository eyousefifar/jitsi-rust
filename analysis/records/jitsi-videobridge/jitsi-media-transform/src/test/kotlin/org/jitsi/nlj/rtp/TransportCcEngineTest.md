---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt
lang: kt
loc: 168
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTCP, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]"
---

## Purpose

Acceptance test for the transport-cc receive-side bookkeeping in `ClassicTransportCcEngine`: how feedback reports update the loss statistics snapshot and the `LossListener` counters.

## In the system

Acceptance check for the `TransportCcEngine` and `ClassicTransportCcEngine` records. It drives `mediaPacketSent`/`rtcpPacketReceived` with `RtcpFbTccPacketBuilder` and a `FakeClock`, with the bandwidth estimator mocked.

## Behavior notes

1. Send packet seq 4, then one feedback reporting 1-4 received: `numMissingPacketReports == 3`, `numPacketsUnreported == 0`, and the loss listener counts 1 received, 0 lost (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:73-95).
2. The same packet reported by two feedback packets (same base 4) counts `numDuplicateReports == 1` and does not double-count the receive (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:96-121).
3. Reporting seq 5 before seq 4 marks 4 lost; a later report of 4 flips it: `numPacketsReportedAfterLost == 1`, listener ends at 2 received / 0 lost (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:122-152).
4. Sending seq 4 then seq 1004 evicts 4 from the 1000-entry history: `numPacketsUnreported == 1` with no loss counted. Test packets are 1300 bytes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:153-166, 61-70).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::transport_cc::tests` behind the `ClassicTransportCcEngine` port. Four tests over a real engine with a mocked estimator trait object and a fake clock. The statistics snapshot fields and the received/lost counter semantics are the acceptance checks; feedback packets are built with the Rust transport-cc builder (same wire form as the `rtcp/transport-cc-feedback.bin` fixture).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `ClassicTransportCcEngine` record's `tests_to_port`. Vector extracts worth porting: media SSRC 123, sequence sets (1..4 base-100us arrival deltas at 100/110/120/130; duplicate base-4 reports), the 1004 eviction step, and 1300-byte packets. No binary fixtures.

## Open questions

none
