---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/MediaJsonSerializer.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/export/MediaJsonSerializer.kt
lang: kt
kind: source
loc: 154
priority: 1
target: bridge
subsystem: control.export
status: done
decision: port
risk: medium
requirements: [R-mx-009]
touchpoints: ["mediajson", "RTP"]
rust_crates: [serde_json, base64]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt"]
fixtures_needed: ["mediajson/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt]]"
---

## Purpose

Encodes outbound conference audio into the `mediajson` wire format for an exporter peer. It maintains one state per SSRC so every stream gets a common, monotonic timestamp and sequence space, and announces each stream with a `start` event before its `media` events.

## In the system

The `Exporter` builds one serializer per connection, wiring `getSourceName` and `getDiarize` to the conference and `handleEvent` to the WebSocket send (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt:169-178). `Exporter.doHandlePacket` calls `encode` per queued audio packet (Exporter.kt:368-376). The index trackers come from the same `nlj/util` family as [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]].

## Behavior notes

1. `encode` holds `synchronized(ssrcsStarted)` for the whole encode, and ignores packets without an endpoint id or payload type (MediaJsonSerializer.kt:59-68).
2. First packet of an SSRC: resolve the tag via `getSourceName`. An unresolved SSRC drops the packet, because media racing colibri signaling is not routed to receivers either, and a placeholder tag would strand later media events (MediaJsonSerializer.kt:70-84).
3. A payload-type change on a live SSRC resets the state and emits a new `start` event, keeping the same tag (MediaJsonSerializer.kt:86-92).
4. `createSsrcState` derives the stream's timestamp offset from wall-clock time since the serializer's `ref` instant, converted into the payload type's clock rate units (MediaJsonSerializer.kt:51-52, 97-105).
5. The `start` event carries: a global incrementing `seq`, tag, media format (encoding name, clock rate, channels defaulting to 1, format parameters), `CustomParameters(endpointId)`, and `diarize` set to true only when requested, so the field is omitted otherwise and the transcriber falls back to its global config (MediaJsonSerializer.kt:107-122).
6. Each `media` event carries tag, rewritten sequence number, rewritten timestamp, Base64 of the RTP payload only (`payloadOffset` to `payloadOffset + payloadLength`), optional audio level, and VAD (MediaJsonSerializer.kt:124-138).
7. `SsrcState` rewrites through `RtpSequenceIndexTracker` and `RtpTimestampIndexTracker`, mapping the 16-bit sequence and 32-bit timestamp spaces to monotonic values offset by the state's start offset (MediaJsonSerializer.kt:140-153).
8. The event `seq` counter is global across all streams and both event types (MediaJsonSerializer.kt:55-56, 108, 126).

## Rust design

A `MediaJsonSerializer` struct in `crates/bridge::export`: `HashMap<u32, SsrcState>`, a global `seq: u64`, and the same three callbacks as constructor parameters, or better, an `Arc<dyn ExporterEventHandler>` for the lookups plus an `mpsc::Sender<Event>` for the sink. `SsrcState` reuses the ported `IndexTracker` modules. Serialization uses the `mediajson` event types with `serde_json`, which are shared with the recorder crate (`crates/recorder` consumes the same format per docs/07 section 3). Base64 encoding uses the `base64` crate on the payload slice, never a buffer copy.

The port keeps the synchronized-block semantics by owning the serializer on the exporter's encode task, so no lock is needed. The wire shape must match exactly: the omitted `diarize` when null (fact 5) is `skip_serializing_if = "Option::is_none"` on the event struct.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize into a reusable `String`/`BytesMut` buffer instead of building an event tree then `toJson()` per packet | One allocation round trip per exported audio packet removed | low | Checklist items 1-2: this runs per exported audio packet; transcription audio at a full conference is hundreds of packets per second per stream (docs/10#5) |
| Skip `clone` of the payload for Base64 by encoding from the packet buffer slice | Zero-copy encode input | low | Checklist item 2: upstream already slices in place (MediaJsonSerializer.kt:133); keep that property |

JSON-per-packet is inherent to the mediajson format; it is wire-compatible overhead the port cannot remove. At 10x scale, Base64 plus JSON dominate this path (checklist item 5).

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/export/MediaJsonSerializerTest.kt` (worklist `test_of` this file). It covers start-on-first-packet, payload-type change, timestamp/sequence rewriting, and the drop cases. Fixtures: `mediajson/` golden `start` and `media` JSON outputs byte-compared against the Rust serializer, including the omitted-`diarize` case.

## Open questions

- Whether any peer requires the exact Jackson field ordering of `toJson()`. The port matches the field set; strict ordering only matters if a consumer string-matches. Resolve against the jibri/recorder consumer when the recorder records exist.
