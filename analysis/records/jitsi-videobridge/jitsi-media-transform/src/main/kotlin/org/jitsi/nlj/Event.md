---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt
lang: kt
loc: 27
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
---

## Purpose

Defines the control events that flow into a transceiver's pipelines outside the packet path. Two events exist: `SetMediaSourcesEvent` (new source descriptions for a receiver) and `SetLocalSsrcEvent` (the bridge's own SSRC for audio or video). Events are the only way the outside world changes pipeline node state after construction.

## In the system

`Transceiver` is the producer. `setLocalSsrc` builds a `SetLocalSsrcEvent` and passes it to both `rtpSender.handleEvent` and `rtpReceiver.handleEvent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:226-229). `setMediaSources` builds a `SetMediaSourcesEvent` carrying the merged and the signaled source arrays, and passes it to the receiver only (Transceiver.kt:241-247). Consumers are `RtpReceiverImpl.handleEvent`, which fans the event out to every node with `NodeEventVisitor` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:308-310), and `RtpSenderImpl.handleEvent`, which switches on `SetLocalSsrcEvent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:337). The receive-side `BitrateCalculator` copies the source array out of the event into its own state (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:162-166).

## Behavior notes

1. `Event` is an empty marker interface; events carry data in fields (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt:20).
2. `SetMediaSourcesEvent` carries two arrays: `mediaSourceDescs` (merged with receiver-local statistics) and `signaledMediaSourceDescs` (as received from signaling). Both arrays are shared by reference, not copied (Event.kt:22-25; Transceiver.kt:243-246).
3. `SetLocalSsrcEvent` carries one `MediaType` and one SSRC (Event.kt:27).

## Rust design

Replace the interface plus subclasses with one closed Rust enum in `bridge::pipeline`:

```rust
enum PipelineEvent {
    SetMediaSources { merged: Arc<[MediaSourceDesc]>, signaled: Arc<[MediaSourceDesc]> },
    SetLocalSsrc { media_type: MediaType, ssrc: u32 },
}
```

docs/07-rust-port-architecture.md#4 puts each endpoint's pipeline on one tokio task with a bounded channel (R-mx-006). Events join the same ordered stream as packets, or a separate control mailbox drained by that task; either way, no node sees an event concurrently with a packet. This removes upstream's shared-array aliasing: `Arc<[MediaSourceDesc]>` snapshots are immutable, so `BitrateCalculator`-side copying (fact in BitrateCalculator.kt:163) becomes an `Arc::clone`. SSRC fits in `u32` (RTP is 32 bits); upstream's `Long` is JVM habit.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): events are per-signaling-change, not per packet. Allocations: one per signaling update, fine. Copies: upstream copies the array at the consumer; the `Arc` snapshot removes it. Locks: none. Syscalls: none. 10x scale: event count tracks endpoint count, not packet rate. Technique: none applies beyond ownership discipline (S3 context); no table rows accepted.

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: this is a two-variant data carrier; behavior is covered by the ported tests of its consumers (`MediaSourceDescTest`, `RtpReceiverNoNewBufferTest`) and by Transceiver tests in a later wave. No fixtures needed.

## Open questions

- Whether the Rust pipeline needs a third event kind once `RtpSenderImpl`'s full event switch is ported (it also handles payload-type and RTCP-reader events, set through other paths). Resolve when the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]] record lands.
