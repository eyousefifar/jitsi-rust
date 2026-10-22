---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/QueueMetrics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/QueueMetrics.kt
lang: kt
loc: 73
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-010]
touchpoints: [prometheus-metrics]
rust_crates: [metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

Registers the queue-drop and queue-exception counters and wires them into the RTP receiver and sender queue error handlers, so queue overflow on the packet path is observable.

## In the system

`Metrics.start()` calls `QueueMetrics.init()` at boot (Metrics.kt:47). `init()` installs a `CountingErrorHandler` into the static `queueErrorCounter` field of `RtpReceiverImpl` and `RtpSenderImpl` (QueueMetrics.kt:50-72). Those queues sit on the per-endpoint packet path (jitsi-media-transform RtpReceiverImpl.kt, RtpSenderImpl.kt).

## Behavior notes

1. Six counters are registered: `rtp_receiver_dropped_packets`, `rtp_receiver_exceptions`, `rtp_sender_dropped_packets`, `rtp_sender_exceptions`, `queue_dropped_packets`, `queue_exceptions` (QueueMetrics.kt:24-48), all under the `jitsi_jvb` namespace (VideobridgeMetricsContainer.kt:23).
2. Every receiver drop increments both the receiver-specific counter and the aggregate `queue_dropped_packets` (QueueMetrics.kt:52-55); sender drops do the same for the sender pair (QueueMetrics.kt:63-66).
3. Every queue exception increments both the specific and aggregate exception counters, for receiver (QueueMetrics.kt:56-59) and sender (QueueMetrics.kt:67-70).
4. The error handlers delegate to `CountingErrorHandler` super methods, which keep the PacketQueue-level statistics (QueueMetrics.kt:52,56,63,67).

## Rust design

In the Rust bridge, receiver/sender queues become bounded `tokio::mpsc` channels per endpoint (docs/10 S3, R-mx-006). Port this as a `QueueMetrics` struct with six `metrics::Counter` handles, plus a `on_queue_drop(queue: QueueKind)` / `on_queue_error(queue: QueueKind, err)` helper that the send-error branches call. Drop ordering (specific + aggregate) must match facts 2-3 exactly so dashboards keep working.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | The counters fire only on drop or error, which is the rare path; the normal per-packet send does no metrics work here (docs/10 §5 item 3 satisfied: zero metrics operations per forwarded packet). |

## Tests and fixtures

No upstream tests exist for this file. A Rust test simulates a full channel and asserts both the specific and aggregate counters increment; no fixtures.

## Open questions

none.
