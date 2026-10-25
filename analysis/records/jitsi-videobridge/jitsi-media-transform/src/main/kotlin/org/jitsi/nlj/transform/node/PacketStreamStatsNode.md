---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt
lang: kt
loc: 74
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP, RTCP]
rust_crates: [metrics, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
---
## Purpose

An `ObserverNode` that feeds every passing packet's length into a `PacketStreamStats` tracker, producing the stream's bitrate and packet rate. The receive instance answers "is this endpoint sending/receiving media"; the send instance feeds endpoint bandwidth statistics.

## In the system

The receiver creates one at the pipeline root, before the demux, so it sees every incoming packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:129, 210; consumed in stats at 314). The sender creates one and fans out *sharing* instances: `packetStreamStats.createNewNode()` is placed at the end of both the RTP and RTCP pipelines, so both branches accumulate into one tracker, exposed through `getPacketStreamStats` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:143, 185, 230, 325; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt:34).

## Behavior notes

1. It is an `ObserverNode`: it reads `packetInfo.packet.length` and forwards untouched (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt:29-37).
2. `snapshot()` returns current bitrate and packet rate plus totals, and writes a time-series point when trace logging is on (PacketStreamStatsNode.kt:41-49; stats internals in jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt:50-64).
3. `createNewNode()` returns a new node sharing the same `PacketStreamStats` instance — the sharing trick that lets multiple pipeline branches feed one tracker (PacketStreamStatsNode.kt:65-69; used at RtpSenderImpl.kt:185, 230).
4. `PacketStreamStats` itself uses atomics and rate trackers with a wall-clock read per update (PacketStreamStats.kt:29-56).
5. Node stats and debug JSON expose `bitrate_bps`, `packet_rate`, `bytes_sent`, `packets_sent` (PacketStreamStatsNode.kt:53-63).

## Rust design

Port as an inline counters step rather than a heap node: the receive stage list updates one `PacketStreamStats` struct (plain counters plus two rate windows, ported from PacketStreamStats.kt) at the root position; the send side keeps ONE stats struct updated from both the RTP and RTCP exits — the fact-3 sharing becomes two updates into the same struct owned by the sender task (R-mx-006: single owner, no atomics needed; upstream needed atomics because send and receive pipelines ran on different executors). Snapshot and time-series emission stay on the stats/tick path only (R-mx-010). The one wall-clock read per packet (fact 4) becomes the batch timestamp captured once per drain.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates nothing per packet here, but takes one `System.currentTimeMillis` and two atomic RMW per packet (fact 4); the port drops the atomics and the clock read. (2) No copies. (3) No locks, but atomic contention across executor threads disappears with single-task ownership. (4) No syscalls. (5) At 10x, the cost is three writes per packet — negligible once atomics leave. (6) S3.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Plain (non-atomic) counters updated once per packet on the owning task, batch timestamp | Removes 1 clock read and 2 atomic RMW per packet | low | docs/10#2 S3: upstream's atomics exist only because two executors touched one tracker; single-task ownership removes the reason |

## Tests and fixtures

No dedicated upstream test; behavior is asserted through the transceiver stats tests (receiver `getTransceiverStats` includes the snapshot, RtpReceiverImpl.kt:314) and `EndToEndHarness`. Port a small Rust unit test over the rate-tracker windows (port of PacketStreamStats.kt) and assert the receive/send stage lists update it. No fixtures. `decision: port` with empty `tests_to_port`: no upstream unit test targets this node.

## Open questions

1. The window length of the rate trackers (in PacketStreamStats/BitrateCalculator defaults) was not read; extract when the stats records land so Rust rate math matches upstream's reported bitrate. resolved: the window lengths are the BitrateCalculator defaults: 5 s window / 100 ms bucket (transient: 1 s / 20 ms), reference.conf:14-21
