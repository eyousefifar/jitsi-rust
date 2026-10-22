---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt
lang: kt
loc: 260
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTCP, NACK, RTP]
rust_crates: [tokio]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
---

## Purpose

Generates NACKs on the receive side. One `StreamPacketRequester` per incoming SSRC tracks the highest sequence number, detects gaps, and sends RTCP NACKs for missing packets, retrying on a fixed interval until the packet arrives or a request cap is hit (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt:39-57).

## In the system

`RetransmissionRequesterNode` (an `ObserverNode`) wraps it and observes every video RTP packet after `DuplicateTermination` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt:29-44; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:249-257). Generated NACKs go out through the receiver's `rtcpSender`, which feeds the sender pipeline (RetransmissionRequester.kt:40; Transceiver.kt:130-140). This is the counterpart of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]], which serves such NACKs from the outgoing cache; docs/02-media-plane.md:66 names the pair (`PacketCacher` + `RetransmissionRequesterNode`). docs/02-media-plane.md:49 (R-mx-001) matters here: because SRTP replay checks are off, retransmissions with duplicate sequence numbers must keep flowing through this logic.

## Behavior notes

1. Per-SSRC requesters live in an LRU map capped at `MAX_SSRCS = 1024`; eviction stops the evicted requester and cancels its scheduled task (RetransmissionRequester.kt:47-55, 257-258).
2. `packetReceived` on a fresh SSRC creates a requester; the first packet only sets the baseline, no gap logic runs (RetransmissionRequester.kt:57-64, 95-99).
3. Gap classification under the `requests` lock (RetransmissionRequester.kt:100-147): equal to highest is a no-op; older removes any pending request and cancels work when none remain (lines 107-115); `isNextAfter` advances highest (117-119); a gap smaller than `maxMissingSeqNums` (100) creates one request per missing seq and schedules work now (121-132); a gap of 100 or more logs a warning, advances highest, clears all requests, and cancels work (134-145).
4. Sequence arithmetic uses 32-bit ints with the rtp-crate helpers `isOlderThan`, `isNextAfter`, `numPacketsTo`, `sequenceNumbersBetween` (RetransmissionRequester.kt:21-23, 107, 117-126).
5. `doWork` builds one NACK from the sorted missing set and sends it, warning when the set reached 100 entries (RetransmissionRequester.kt:187-200).
6. After each NACK every requested entry counts up and is removed at `MAX_REQUESTS = 10`; the next retry is scheduled at `now + REQUEST_INTERVAL` (150 ms) while requests remain, else work is cancelled (RetransmissionRequester.kt:202-229, 253-255).
7. The scheduler handle is replaced on every due-time change; `NO_REQUEST_DUE` is an `Instant.MAX` sentinel, not a packet-space value (RetransmissionRequester.kt:84-86, 160-185). `stop()` halts scheduling and clears requests, on LRU eviction and node stop (RetransmissionRequester.kt:66-71, 150-158; RetransmissionRequesterNode.kt:39-42).

## Rust design

`RetransmissionRequester { streams: LruCache<u32, StreamPacketRequester>, sender: mpsc::Sender<RtcpPacket> }` owned by the endpoint receive task. Replace the shared `ScheduledExecutorService` with one per-endpoint timer: `tokio::select!` over the endpoint channel and a `tokio::time::Sleep` for the earliest due time, or a small binary-heap timer wheel per endpoint (docs/10#2 S7 batches BWE/stats/pacing ticks). This removes per-SSRC scheduled futures and the `taskHandleLock` entirely: with single-task ownership there is no concurrent access, so `synchronized(requests)` and `AtomicBoolean running` disappear (R-mx-006).

`StreamPacketRequester { highest: i64, requests: BTreeMap<u32, Request> }`: a `BTreeMap` gives the sorted missing set directly (fact 5) instead of `toSortedSet` copy per NACK (RetransmissionRequester.kt:231). Sequence numbers stay as extended 32-bit values exactly as upstream (fact 4); the rtp-crate comparison helpers port into `crates/bridge::rtp::seq`. Keep facts 3, 6, and the 100/1024/10/150-ms constants byte-for-byte: they shape NACK storms clients can observe.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): per received packet the cost is a map lookup plus compare (no allocation on the common in-order path); a gap allocates one request object per missing seq (fact 3); each NACK copies the key set into a sorted set (fact 5); two locks and up to two scheduler operations per state change; no syscalls (packets go to a channel); at 10x scale the failure mode is one scheduled task per SSRC with churn.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `BTreeMap` for requests; drop the per-NACK sorted copy | Removes one O(n log n) copy per 150 ms per lossy stream | low | Fact 5; docs/10#5 item 1-2 |
| Per-endpoint single timer instead of one `ScheduledFuture` per SSRC | Fewer wakeups and no handle lock; reservation under the 1024-SSRC cap stays bounded | low | Docs/10#2 S7 (one timer wheel); with 1024 SSRCs upstream holds up to 1024 live tasks |
| Cancel-and-reschedule only when the due time moves materially (upstream TODO) | Fewer timer churns on bursts | low | Upstream notes the idea at RetransmissionRequester.kt:173; safe because the effect is only when work runs, and work is idempotent |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/StreamPacketRequesterTest.kt` (147 lines) with a fake clock: no work for in-order packets, NACK on gap, the 10-request cap, stop-after-receive, multi-packet and spread-out NACKing, and the large-jump reset (test contexts at lines 48-145). One `fixtures/rtcp/` NACK byte blob verifies the built packet's wire form; risk is medium.

## Open questions

- `maxMissingSeqNums = 100` is a constructor default with no config key (RetransmissionRequester.kt:82). Confirm no production caller overrides it; current grep shows only the default construction (RetransmissionRequesterNode.kt:30).
