---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt
lang: kt
kind: source
loc: 78
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [parking_lot]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

Runtime on/off switch around one `PcapWriter` per pipeline direction. `enable()` opens a capture file, `disable()` closes it, and observer nodes attached in the pipelines call `observe` only while a writer exists. Gated by configuration so production deployments can forbid plaintext captures.

## In the system

Each transceiver direction owns one: `RtpReceiverImpl` with prefix `<id>-rx` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:144) and `RtpSenderImpl` with prefix `<id>-tx` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:138). The toggle is the debug feature `Features.TRANSCEIVER_PCAP_DUMP` (RtpReceiverImpl.kt:326-339, RtpSenderImpl.kt:293-302), which `Endpoint` maps from its debug-features control surface (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:588). `stop()` on either pipeline disables the writer (RtpReceiverImpl.kt:352, RtpSenderImpl.kt:371). Observer placement puts every tap on the plaintext side: rx rtp after SRTP decrypt (RtpReceiverImpl.kt:227, 232), rx rtcp after SRTCP decrypt (RtpReceiverImpl.kt:267-268), tx rtp and tx rtcp before encryption (RtpSenderImpl.kt:183-184, 218, 229).

## Behavior notes

1. `enable()` throws `IllegalStateException` when config `jmt.debug.pcap.enabled` is false; otherwise it creates the writer once under a lock (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/ToggleablePcapWriter.kt:33-43, 75).
2. The capture file is `<PcapWriter.directory>/<prefix>-<ISO instant>.pcap` (ToggleablePcapWriter.kt:40).
3. `disable()` closes the writer and clears the reference; `isEnabled()` is a null check (ToggleablePcapWriter.kt:45-52).
4. When config `jmt.debug.pcap.start-enabled` is true the writer starts in the `init` block (ToggleablePcapWriter.kt:68-72, 76).
5. `newObserverNode` hands out `ObserverNode` instances whose `observe` is a no-op while the writer is null; both a `PacketInfo` and a raw buffer overload exist (ToggleablePcapWriter.kt:54-66).
6. Defaults: `enabled = false`, `start-enabled = false`, directory `/tmp` (jitsi-media-transform/src/main/resources/reference.conf:209-220).

## Rust design

`ToggleablePcapWriter { inner: Mutex<Option<PcapWriter>>, allowed: bool, prefix: String }`. The mutex stays: the debug REST/colibri surface can toggle from another task while the endpoint task observes. The observer nodes become pipeline steps holding an `Arc<ToggleablePcapWriter>`; when inner is `None` the step is one atomic load and return, which keeps the disabled hot path trivial (R-mx-006). Config keys keep upstream names and defaults (fact 6). File naming keeps the prefix-plus-timestamp scheme so tooling stays compatible. The enable-when-forbidden error becomes `anyhow`/typed `Error` returned to the control surface instead of an exception.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): per packet the cost is one null/lock-free check when disabled and one mutex-guarded call when enabled; allocation and copy costs belong to `PcapWriter` (see its record). No lock removal is proposed: the toggle crosses tasks legitimately. No section 2-4 technique applies: none applies, debug-only path, off by default.

## Tests and fixtures

No upstream test covers this class (grep over `jitsi-media-transform/src/test` found none); `tests_to_port` is empty for that reason. The Rust port adds unit tests: forbidden-enable returns an error, enable-observe-disable-close cycle writes the expected file name pattern, and observer calls before enable and after disable are no-ops.

## Open questions

- Whether multiple observer nodes sharing one writer need interleaving protection beyond the pcap writer's own serialization is unknown; upstream relies on the pipeline's single-threaded executor. Resolve when the Node.kt record's concurrency model is finalized.
