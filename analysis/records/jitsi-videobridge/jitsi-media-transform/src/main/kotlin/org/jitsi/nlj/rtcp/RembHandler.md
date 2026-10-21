---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt
lang: kt
loc: 72
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [RTCP, REMB, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]"
---

## Purpose

Consumes REMB packets received from an endpoint and forwards the bitrate estimate to bandwidth listeners. When the endpoint supports transport-cc, REMB is unexpected and ignored with a once-per-endpoint warning (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt:30-45).

## In the system

Constructed and registered in `RtpReceiverImpl`: its single listener forwards estimates to the transceiver event handler as `bandwidthEstimationChanged` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:137-142, 204-205). REMB packets are never forwarded by `RtcpTermination`; they are only notified (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:77-79, 104). The `supportsTcc` flag comes from the payload-type feedback set ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]] fact 1; StreamInformation.kt:184). docs/02-media-plane.md:68 names `RembHandler` as the REMB feature, docs/02-media-plane.md:120-122 places REMB on the RTCP inbound path ("REMB, NACK, and PLI become internal events"), and docs/02-media-plane.md:161-166 describes REMB as the legacy-sender feedback channel next to transport-cc.

## Behavior notes

1. `rtcpPacketReceived` filters to `RtcpFbRembPacket` (RembHandler.kt:40-45).
2. With `supportsTcc` true: the REMB is dropped, a warning is logged once per handler instance, and the static `endpointsWithSpuriousRemb` counter increments once per endpoint (RembHandler.kt:51-62).
3. Otherwise every listener gets `bandwidthEstimationChanged(rembPacket.bitrate.bps)` (RembHandler.kt:63-64).
4. Listeners are a `CopyOnWriteArrayList`; `addListener` can grow it at runtime (RembHandler.kt:37-49).

## Rust design

`RembHandler { listeners: Vec<BandwidthListener>, saw_spurious_remb: bool }` on the endpoint receive task. The spurious counter becomes a process-wide `metrics::Counter` incremented once per endpoint (replacing the static `AtomicInteger`, RembHandler.kt:67-71). Listener registration happens once at endpoint construction in the port (RtpReceiverImpl.kt:138-142), so the listener list is fixed and the copy-on-write list becomes a plain `Vec`. This drops no observable behavior: upstream never removes listeners (unverified — grep shows only the single registration site above).

## Performance opportunities

None applies. One RTCP packet per endpoint per second at most (REMB cadence set by client senders (RFC 5104 experimental draft)); work is a flag check and a callback. No allocation on the non-spurious path, no locks, no syscalls. The once-only warning (fact 2) is upstream's own log-rate protection.

## Tests and fixtures

No dedicated upstream test (`tests_to_port` empty for this reason). Port acceptance: a unit test with a `fixtures/rtcp/` REMB packet covering facts 2-3 (ignored under TCC, propagated without TCC, warning only once). Cover this in the `TransportCcEngine`/bandwidth-estimation test module rather than a new file.

## Open questions

- Whether any deployment adds REMB listeners beyond the transceiver event handler. Resolve by grepping `addListener(` on `RembHandler` across the corpus; current grep shows one call site (RtpReceiverImpl.kt:138-142).
