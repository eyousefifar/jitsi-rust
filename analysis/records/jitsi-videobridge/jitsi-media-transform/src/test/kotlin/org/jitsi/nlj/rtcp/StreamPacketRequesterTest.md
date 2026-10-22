---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt
lang: kt
loc: 147
kind: test
priority: 2
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTCP, NACK, RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
---

## Purpose

Kotest spec for `RetransmissionRequester.StreamPacketRequester`: when a sequence gap triggers a NACK, what the NACK contains, how often it repeats, and when it gives up. Runs on a `FakeScheduledExecutorService`.

## In the system

Listed in the `tests_to_port` of `RetransmissionRequester`. Constructed per SSRC (123) with the fake scheduler and a capturing rtcp sender.

## Behavior notes

1. In-order or duplicate packets schedule nothing; the first gap (1 then 3) schedules exactly one job whose NACK lists missing seq 2 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt:48-79).
2. A NACK for one missing packet repeats 10 times and then does not reschedule; the missing packet arriving clears the pending job immediately (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt:80-95).
3. A wide gap (1 then 10) is one NACK listing sorted seqs 2..9, re-sent 10 times; gaps accumulating over time each get their own 10 repeats (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt:97-135).
4. A sequence jump past the max (to 3000) resets the requester and clears all pending NACK work (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt:137-145).

## Rust design

Port in `crates/bridge::nlj::rtcp::retransmission_requester::tests` over the ported per-SSRC requester with an injected clock/scheduler. Preserve the two constants the spec implies: 10 NACK retries per missing packet and the reset threshold (3000 > max jump). The missing-seq set must be sorted on the wire. Safe: NACK content is client-visible RTCP.

## Performance opportunities

none applies — a test file.

## Tests and fixtures

Port target: `crates/bridge::nlj::rtcp::retransmission_requester::tests`. Vectors worth keeping: gap ladder 1,3 / 1,10 / 1,3,5,7 and the sorted `2..9` expectation; repeat count 10; jump-to-3000 reset. No wire fixtures.

## Open questions

none
