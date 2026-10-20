---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt
lang: kt
loc: 21
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt]]"
---

## Purpose

Enumerates debug features toggleable on a transceiver at runtime. Exactly one feature exists today: `TRANSCEIVER_PCAP_DUMP`, which turns per-endpoint pcap capture of the receive and send pipelines on or off.

## In the system

`RtpReceiver` and `RtpSender` expose `setFeature`/`isFeatureEnabled` taking this enum (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt:62-63; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt:57-58). `RtpReceiverImpl` maps `TRANSCEIVER_PCAP_DUMP` to its `toggleablePcapWriter` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:326-340). `Transceiver.setFeature` forwards to both sides (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:385-388). The top caller is `Endpoint.setFeature`, reached from the debug REST surface (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:586-600).

## Behavior notes

1. The enum has a single constant, `TRANSCEIVER_PCAP_DUMP` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt:19-21).
2. The pcap writer node is inserted unconditionally in the receive pipeline; the feature only toggles it (RtpReceiverImpl.kt:232, 326-334). `unverified` whether the send-side writer is unconditional too; the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]] record will confirm.

## Rust design

A one-variant Rust enum `Feature { TransceiverPcapDump }` in `bridge::pipeline`, or a plain `bool` on the endpoint debug control. Keep it as an enum: upstream added features by extending this type, and the REST debug surface keys on it. The pcap tap is a diagnostic node behind an `AtomicBool` check per packet; when disabled, the branch is a single predictable load. pcap writing itself uses a background file task fed by a bounded channel, so the pipeline never blocks on disk I/O (R-mx-006).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): disabled cost is one atomic load per packet; enabled cost is a debug mode. No allocations, copies, locks, or syscalls on the normal path. At 10x scale nothing here breaks. No section 2/3/4 technique applies; "none applies" because the feature is a diagnostics switch.

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: one enum constant plus a toggle mapping; acceptance comes from the endpoint debug REST tests when the `bridge` crate control surface lands. No fixtures.

## Open questions

- none
