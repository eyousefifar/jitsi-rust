---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt
lang: kt
loc: 54
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: [RTCP]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

Two data classes that bundle the per-transceiver statistics snapshots into one object: `TransceiverStats` for the whole transceiver, `RtpReceiverStats` for the receive side. Each field knows its JSON key, so the bundle serializes directly into the endpoint stats output (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt:27-54).

## In the system

`Transceiver.getTransceiverStats` assembles it from the connection stats snapshot, the receiver stats, and four sender-side snapshots (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:356-363). `RtpReceiverStats` is assembled in `RtpReceiverImpl.getStats` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:311-315). Downstream consumers: `Endpoint` reads `rtt` and builds its endpoint stats (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:1003, 1075), `PacketRateLoadSampler` drives load shedding (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt:30), `VideobridgePeriodicMetrics` exports periodic metrics (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt:257), and `Relay` reads stream rates (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:1007-1032). This is the data shape behind the R-mx-010 stats surfaces.

## Behavior notes

1. `TransceiverStats` fields: connection snapshot, receiver stats, outgoing stats, outgoing packet stream stats, transport-cc engine stats, keyframe requester stats (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt:27-34).
2. JSON keys: `endpoint_connection_stats`, `rtp_receiver_stats`, `outgoing_stats`, `outgoing_packet_stream_stats`, `tcc_engine_stats`. The keyframe requester stats are held but not serialized (TransceiverStats.kt:35-42).
3. `RtpReceiverStats` JSON keys: `incoming_stats`, `packet_stream_stats`, `video_parser_stats` (TransceiverStats.kt:44-54).

## Rust design

Port as plain structs `TransceiverStats` and `RtpReceiverStats` with `#[derive(Serialize)]` and `#[serde(rename_all)]`/explicit renames matching facts 2 and 3 exactly, since these keys are user-visible in `/colibri/stats` output. Each member is a `Snapshot` type owned by its producer record ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]], [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt]], and the sender/receiver tracker snapshots). Keep fact 2's asymmetry (keyframe stats present in the struct, absent from JSON) as `#[serde(skip)]` so Rust consumers can still read it.

## Performance opportunities

None applies. Assembled on stats queries only; no packet-path work (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test targets this file. The port asserts the JSON keys of facts 2 and 3 in the stats-endpoint tests. That is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

none
