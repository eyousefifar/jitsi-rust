---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt
lang: kt
loc: 340
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTCP, transport-cc]
rust_crates: [tracing]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt"]
fixtures_needed: ["rtcp/transport-cc-feedback.bin"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
---
## Purpose

The sender-side transport-cc engine ("classic" GoogleCC): it records the send time and length of every outgoing video packet, then matches incoming `RtcpFbTccPacket` feedback reports against that history. Matches feed the `BandwidthEstimator` (arrival deltas and losses), fire loss notifications, and update counters. This implements the "at least one delay-based estimator" half of R-mx-003, consuming feedback the receive side generates (TccGeneratorNode) — see docs/04-protocol-reference.md transport-cc.

## In the system

`RtpSenderImpl` constructs it with a `GoogleCcEstimator` when `BandwidthEstimatorConfig.engine` is `GoogleCc`; `GoogleCc2` selects `GoogCcTransportCcEngine` instead (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:122-131; enum at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt:35-38). Wiring: `rtcpEventNotifier.addRtcpEventListener(transportCcEngine)` delivers received RTCP feedback (RtpSenderImpl.kt:198; notifier at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt:30-48). `TccSeqNumTagger` assigns per-sender transport-cc sequence numbers starting at 1 to video packets only and reports the send via `packetInfo.onSent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:36-63). RTT arrives from `RtpSenderImpl.onRttUpdate` (RtpSenderImpl.kt:248); statistics surface through `getTransportCcEngineStats` and node stats JSON (RtpSenderImpl.kt:327,359). Loss listeners come from the base class ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]], consumed by `LossTracker` per [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]).

## Behavior notes

State: a 1000-entry sent-packet history, the two reference-clock instants, counters, and the last RTT (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:73-91).

1. The first received TCC packet fixes the clock rebasing: `remoteReferenceTime = BaseTime()`, `localReferenceTime = now`; later arrival times are converted with `arrivalLocal = currArrivalTimestamp - (localReferenceTime - remoteReferenceTime)` (ClassicTransportCcEngine.kt:108-114, 158-159). `BaseTime()` is `Instant.EPOCH + base_time_ticks * kBaseScaleFactor` and report deltas are 250 us per tick (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt:157,457,473, ReceivedPacketReport deltaDuration at 59-60).
2. Report loop: each `PacketReport` carries a 16-bit sequence number; the engine looks up the sent detail (ClassicTransportCcEngine.kt:116-118).
3. Report for an unsent sequence with `ReceivedPacketReport`: advance the arrival clock, record the seq as missing, count `numMissingPacketReports` (ClassicTransportCcEngine.kt:120-127).
4. `UnreceivedPacketReport` on an `Unreported` detail: feed `processPacketLoss`, mark `ReportedLost`, count reported and reported-lost, and notify loss listeners `packetLost(1)` under `synchronized(this)` (ClassicTransportCcEngine.kt:130-142).
5. `ReceivedPacketReport` on `Unreported`/`ReportedLost`: advance the arrival clock; if previously lost, move the counters to after-lost (decrement lost, increment after-lost); feed `processPacketArrival(now, sendTime, arrivalLocal, seq, length, previouslyReportedLost)`; notify listeners `packetReceived(previouslyReportedLost)`; mark `ReportedReceived` (ClassicTransportCcEngine.kt:144-175).
6. A repeat receive report on `ReportedReceived` only counts `numDuplicateReports` (ClassicTransportCcEngine.kt:177-178).
7. After each TCC packet, `bandwidthEstimator.feedbackComplete(now)` fires (ClassicTransportCcEngine.kt:183). Missing seq nums produce one warn log with ranged seq lists, history size, and last RTT, then the list clears (ClassicTransportCcEngine.kt:185-208).
8. `mediaPacketSent` stores `(length, now)` keyed by `tccSeqNum and 0xFFFF`; an insert rejected as too old logs a warning and drops the record (ClassicTransportCcEngine.kt:215-228). `mediaPacketTagged` is a no-op in this engine (ClassicTransportCcEngine.kt:211-213).
9. The history is an `ArrayCache` of size `MAX_OUTGOING_PACKETS_HISTORY = 1000` (an "uninformed value" upstream, meant to cover RTT plus margin); items are stored without cloning (identity lambda), and eviction of an `Unreported` item increments `numPacketsUnreported` (ClassicTransportCcEngine.kt:298-308, 331-339; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:84-112).
10. Sequence lookup maps the 16-bit seq to a 64-bit index: lookups use `interpret` (does not advance the rollover counter, so odd feedback cannot corrupt it) while inserts use `update` (ClassicTransportCcEngine.kt:310-329; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt:95-101).
11. Because stored items are not cloned on read (fact 9 identity clone), the engine mutates the cached `PacketDetail.state` in place (ClassicTransportCcEngine.kt:133,174; ArrayCache.kt:274-276).
12. Counters are `LongAdder`s; `getStatistics` snapshots all six plus the estimator's stats, and `toJson` names them `numPacketsReported`, `numPacketsReportedLost`, `numDuplicateReports`, `numPacketsReportedAfterLost`, `numPacketsUnreported`, `numMissingPacketReports`, `bandwidth_estimator_stats` (ClassicTransportCcEngine.kt:61-66, 230-296).
13. `start`/`stop` are empty (ClassicTransportCcEngine.kt:244-246).
14. Threading: inserts happen on the send path (`onSent` from the socket writer), feedback on the RTCP receive path; the synchronized `ArrayCache` and `synchronized(this)` listener loops carry that (ArrayCache.kt:68-78; ClassicTransportCcEngine.kt:136,169).

## Rust design

`struct ClassicTransportCcEngine` in `bridge::pipeline`, owned by the sender on the endpoint task (R-mx-006, docs/07-rust-port-architecture.md#4). Fields: `remote_ref: Option<Instant>`, `local_ref: Option<Instant>` replacing the `NEVER` sentinel, `last_rtt: Option<Duration>`, six `u64` counters, `loss_listeners: Vec<Box<dyn LossListener>>`, `estimator: Box<dyn BandwidthEstimator>`, and the history.

History: fixed ring `[PacketDetail; 1000]` with `PacketDetail { length: u16, send_time: Instant, state: DetailState }` and `enum DetailState { Unreported, ReportedLost, ReportedReceived }` — index arithmetic ported from `ArrayCache` plus the `RtpSequenceIndexTracker` interpret/update split (facts 9-11). No heap per packet, and the in-place state mutation of fact 11 becomes natural `&mut` access.

Clock: take a `Clock`-like injectable instant source (tests use `FakeClock`, jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:31, 38). Feedback intake stays `rtcp_packet_received(&mut self, ...)` behind the RTCP notifier equivalent; `mediaPacketSent` arrives through the `on_send` slot of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] (the TccSeqNumTagger variant). With single-task ownership all `synchronized` blocks are dropped (S3); counters need no atomics. Warn logs use `tracing` with lazy field formatting. The `mediaPacketTagged` hook stays in the trait (GoogCC2 uses it) as a default no-op.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) one `PacketDetail` object per sent video packet (ClassicTransportCcEngine.kt:218) and one list clear per TCC packet; the fixed ring makes inserts allocation-free. (2) No packet-data copies — only metadata (length, instants). (3) Upstream takes the `ArrayCache` monitor per insert and per lookup, plus `synchronized(this)` per loss notification (fact 14); endpoint-task ownership removes all of them. (4) No syscalls. (5) At 10x: 1000-entry history bounds memory; the first wall is lock traffic across the RTCP and send paths, then estimator cost (its own record). (6) S3 primarily; S7 does not apply (no timers here).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed-ring history with by-value entries (no heap per sent packet) | Removes one allocation per outgoing video packet | low | docs/10#2 S1: fixed 1000-slot table already allocated; boxing per insert is pure churn |
| Single-task engine ownership; drop ArrayCache monitor and listener locks | Removes 2-4 lock acquisitions per sent packet and per feedback report | low | docs/10#2 S3: send and feedback both originate from the same endpoint's ordered processing |

## Tests and fixtures

Port `TransportCcEngineTest.kt` wholesale: missing packet reports, duplicate reports, packets reported after lost, and eviction-driven unreported counting, all against a mocked estimator with a fake clock (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:73-171). Fixture `rtcp/transport-cc-feedback.bin`: one real `RtcpFbTccPacket` (base time plus received/unreceived chunk mix) built with the upstream builder semantics — the risk: high gate requires it, and it doubles as the wire oracle for the feedback parser record.

## Open questions

- Which engine is the deployable default (`jmt.bwe.estimator.engine` config default) is not visible in this file; `unverified`. Resolve when the `BandwidthEstimatorConfig` record is written — the Rust port must default to the same engine or gate parity tests on both. — blocker: needs the referenced upstream source (not under reference/)
- `RtcpFbTccPacket` chunk decoding (run-length vs status-vector chunks) is that record's scope; this record consumes its iterator only.
