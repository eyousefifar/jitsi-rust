---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt
lang: kt
loc: 181
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-010]
touchpoints: [RTCP]
rust_crates: [tokio, serde_json]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
---
## Purpose

Endpoint-level connection stats: RTT measured from the SR/RR exchange (RFC 3550 section 6.4.1), plus incoming and outgoing loss trackers. It listens to sent and received RTCP and notifies RTT listeners (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:49-181).

## In the system

`Transceiver` owns one instance and wires it: incoming loss from the receiver's loss events, outgoing loss from the sender's transport-cc engine, RTCP events from the notifier, and it registers the sender and receiver as RTT listeners (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:86, 157-163). RTT consumers: `RtpSenderImpl.onRttUpdate` feeds the NACK handler, the keyframe requester, and the transport-cc engine (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:245-248); `RtpReceiverImpl.onRttUpdate` feeds the remote bandwidth estimator (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:355-356); `Endpoint.getRtt` exposes it upward (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1003). Snapshots feed `TransceiverStats` and the debug state (Transceiver.kt:349, 356-363). `Relay` registers its own listener (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:248).

## Behavior notes

1. Every sent SR records a `(senderSsrc, compactedNtpTimestamp) -> send time` entry in an LRU capped at 200 entries, wrapped in a synchronized map (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:40-44, 72-73, 116-127).
2. Received SR and RR packets are handled the same way: each report block is processed (EndpointConnectionStats.kt:102-114).
3. A report block with both `lastSrTimestamp` and `delaySinceLastSr` zero is skipped: the receiver had no SR data (EndpointConnectionStats.kt:130-137).
4. A block without a known arrival time cannot produce RTT and is skipped (EndpointConnectionStats.kt:138-143).
5. DLSR converts from 1/65536 seconds to nanoseconds; a remote processing delay over 5 minutes is discarded as bogus (EndpointConnectionStats.kt:146-152).
6. RTT = (arrival time minus SR send time) minus DLSR, in milliseconds. Values above 7 seconds, and negative values, are logged and discarded (EndpointConnectionStats.kt:154-170).
7. An accepted value overwrites `rtt` and notifies all listeners; a missing SR entry just logs (EndpointConnectionStats.kt:172-179).
8. Loss trackers are `LossTracker`s: 60-second windows, 1-second buckets, with a receive event able to retract a previously reported loss (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt:23-45).
9. Snapshot JSON keys: `rtt`, `incoming_loss_stats`, `outgoing_loss_stats` (EndpointConnectionStats.kt:61-65).

## Rust design

Port as `EndpointConnectionStats` owned by the transceiver state. Fields: `sr_sent_times: LruCache<(u32, u32), Instant>` capped at 200, `rtt: f64` under a small mutex or inside the endpoint task, and two `LossTracker`s. The `RtcpListener` callbacks become messages or direct calls on the RTCP handling path. Keep facts 3 to 7 numerically exact: the DLSR divisor, the 5-minute and 7-second sanity bounds, and the negative check are the difference between a stable RTT signal and garbage from broken receivers. Listeners become `tokio::sync::watch` on the RTT value or a small callback list invoked on the endpoint task, matching the R-mx-006 ownership model. Snapshot JSON keeps fact 9's keys for R-mx-010.

The `(ssrc, timestamp)` key matters: an SSRC alone collides after timestamp reuse; keep the pair.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this code runs per RTCP packet, not per RTP packet. Items 1-4 are minor here (one LRU write per SR, one lookup per report block). Item 6: S3 applies lightly.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Read RTT via a `watch` channel instead of listener fan-out on every update (fact 7) | One wakeup per consumer only when RTT changes; no CopyOnWriteArrayList walk | low | RTT updates are rare (per RR); listeners poll it into rate controllers anyway (docs/10#2 S3) |

## Tests and fixtures

Port `EndpointConnectionStatsTest` (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt); it drives the SR/RR exchange with a fake clock. Fixture: an `rtcp/` SR+RR pair with matching NTP timestamps and DLSR, for a golden RTT value including the sanity-rejection cases of facts 5 and 6.

## Open questions

1. Whether the 7-second RTT ceiling (fact 6) ever rejects legitimate satellite-link values; upstream chose it deliberately. blocked: the rationale lives in the upstream issue tracker, not the code — the local jitsi-videobridge clone is too shallow for history (`git log -S` finds only the file's introduction commit), so the upstream-issues grep during the observability port remains the resolution path.
