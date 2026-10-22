---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapterTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapterTest.kt
lang: kt
loc: 692
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/", "rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt]]"
---

## Purpose

Unit tests of `TransportFeedbackAdapter`, the bridge between RTCP transport-cc/CCFB feedback and the BWE `PacketResult` stream. Loosely ported from WebRTC `transport_feedback_adapter_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapterTest.kt:49-54).

## In the system

Acceptance check named in the TransportFeedbackAdapter.kt record's `tests_to_port`. Every scenario runs twice through `FeedbackType`: legacy TCC packets and CCFB packets, built and re-parsed through the wire builders (TransportFeedbackAdapterTest.kt:195-221). This makes it the only bwe2 test that exercises real RTCP serialization — it doubles as a wire-format check for docs/04 transport-cc elements.

## Behavior notes

1. `AdaptsFeedbackAndPopulatesSendTimes` sends 2 SSRCs x 3 packets (ssrc = s+3, transport seq from 99, send times EPOCH+200 ms step 10 ms, receive EPOCH+100 ms step 13 ms) and compares every adapted field; CCFB arrival times may differ only by the same constant plus 1000/1024 ms rounding (TransportFeedbackAdapterTest.kt:72-132).
2. Unreceived packets are expressed as `receiveTimestamp = NEVER`; only unreceived packets between received ones are inferable, so trailing gaps must be included in feedback (TransportFeedbackAdapterTest.kt:257-286).
3. Dropped and reordered input: send-side drops before seq 1 and receive-side after seq 3 shrink the vector to the intersection; arrival reordering keeps sequence-number order; duplicate `processSentPacket` calls return null (TransportFeedbackAdapterTest.kt:288-482).
4. Time-base and in-flight accounting: send/receive deltas stay continuous across separate feedback messages; `dataInFlight` is 200 then 500 bytes on send, and the feedback reports what remains in flight; CCFB carries ECN marking and flips `transportSupportsEcn` false on any kNotEct packet (TransportFeedbackAdapterTest.kt:484-690).

## Rust design

Port as `crates/bridge::bwe::transport_feedback_adapter::tests` with a `FeedbackType` enum parameterizing TCC/CCFB over every test, mirroring the upstream table. The `PacketTemplate` struct maps directly. TCC wrap test needs `kDeltaScaleFactor * (1 << 8) * ((1 << 23) - 1) ± 64 ms` (TransportFeedbackAdapterTest.kt:343-359).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::transport_feedback_adapter::tests`. Fixtures needed: real RTCP TCC and CCFB binary samples under `analysis/fixtures/rtcp/` would strengthen the wire check; the builders here can generate them during the port. Key vectors: the ±1000/1024 ms CCFB tolerance, `kPacingInfo0 = (0, 5, 2000)`, packet sizes 100/200/300 bytes, `firstTransportSequenceNumber = 99`.

## Open questions

The Rust RTCP TCC/CCFB builders must exist before these tests compile; sequence them after the `crates/protocol` RTCP work and cite docs/04 transport-cc sections there.
