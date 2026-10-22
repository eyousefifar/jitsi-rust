---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt
lang: kt
loc: 558
kind: source
priority: 1
target: bridge
subsystem: control.export
status: done
decision: port
risk: medium
requirements: [R-mx-009]
touchpoints: ["connect@jitsi:colibri2", "mediajson"]
rust_crates: [tokio-tungstenite, tokio, serde_json, tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt"]
fixtures_needed: ["mediajson/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/MediaJsonSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
---

## Purpose

One outbound WebSocket client to an external mediajson peer (a recorder, transcriber, or translator). It ships filtered outbound audio through `MediaJsonSerializer`, receives transcription, translation, and sending-change events back, and keeps the connection alive with a ping/pong loop and exponential-backoff reconnects.

## In the system

`ExporterWrapper` creates one `Exporter` per colibri2 `connect` and owns its lifecycle; `Conference` holds the wrapper and puts its exporters into the conference send loop as `PotentialPacketHandler`s (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:242, 336, 1413-1423). `Conference` implements `ExporterEventHandler` for the callbacks (Conference.java:1683-1884). This is the jvb side of the `connect` element that [[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]] parses and the wave-15 JSON records mirror.

## Behavior notes

1. `wants` gates the send path: only connected exporters, only audio, only audio whose SSRC resolves through `getAudioSourceName`, and only sources named in `exports` unless `exports` is empty, which means all audio (Exporter.kt:188-193).
2. Accepted packets queue into a `PacketInfoQueue` of 1024 on the IO pool; the handler encodes via `MediaJsonSerializer` and always returns the buffer to the pool (Exporter.kt:102-109, 368-376). A packet arriving while disconnected returns its buffer immediately (Exporter.kt:378-384).
3. On connect open: rebuild the serializer, cancel pending reconnects, start ping, send `SourcesEvent` if exports or requests are non-empty, then `InfoEvent` with application, version, and region (Exporter.kt:139-151, 297-309).
4. On close: a connection older than `stable-connection-threshold` (default 30 s) resets the attempt counter, which prevents tight reconnect loops; status 1011 counts as an internal error; reconnects are scheduled unless shutting down (Exporter.kt:117-137; reference.conf:452-460).
5. Reconnect backoff: attempt 1 is immediate, then base (1 s) doubling per attempt, capped at max-delay (30 s); the cap math computes in Double so overflow clamps instead of going negative (Exporter.kt:549-556). `max-reconnect-attempts` is optional; unset means never give up (Exporter.kt:533-535; reference.conf:448-449).
6. Ping loop: every `pingIntervalMs` send a `PingEvent` with an incrementing id, schedule a timeout of `pingTimeoutMs`; a matching `PongEvent` cancels the timeout. A ping timeout closes the socket and forces a reconnect (Exporter.kt:227-238, 311-365, 334-341). Defaults when ping is enabled without values: interval 10000, timeout 3000 (ExporterWrapper.kt:205-207).
7. Inbound dispatch: `TranscriptionResultEvent`, `MediaEvent`, and timestamped `StartEvent`/`StopEvent` (talk brackets at 48 kHz RTP timestamps) go to the event handler; plain start/stop and everything else only count metrics; parse failures count and log (Exporter.kt:215-291).
8. `update(exports, requests)` changes only the source lists on a live connection and resends `SourcesEvent` (Exporter.kt:199-212). `ExporterWrapper` rejects every other live change before this runs (ExporterWrapper.kt:270-282).
9. `stop` sends `SessionEndEvent`, closes with the SHUTDOWN status, disconnects, and closes the queue (Exporter.kt:434-448).
10. The shared `WebSocketClient` reuses the colibri WebSocket idle timeout config (Exporter.kt:477-481). Ten per-instance counters plus ten global counters feed `debugState` (Exporter.kt:90-100, 450-475, 483-531).

## Rust design

One `Exporter` task in `crates/bridge::export`:

- The WebSocket client is `tokio-tungstenite` over tokio, with the custom headers applied at upgrade. One tokio task owns the connection; a `CancellationToken` replaces `isShuttingDown`.
- The packet path replaces the `PacketInfoQueue` with a bounded `tokio::mpsc` channel (capacity 1024) per docs/10#2 S3; the consumer encodes through the `MediaJsonSerializer` port and drops the buffer handle.
- Reconnect state machine: attempt counter, backoff per fact 5 (keep the Double-space clamp), and the stable-connection reset per fact 4, driven by `tokio::time::sleep`.
- Ping loop as a `tokio::time::interval` task with a `oneshot` timeout per ping; matching-id check stays exact.
- Inbound parse stays per-message `serde_json` into the `mediajson` event types; this is per-control-message, not per-packet (docs/10#2 S6 does not justify simd-json here because transcription volume is low).
- Metrics: port the ten global counter names unchanged (`exporter_websocket_failures`, and so on, Exporter.kt:483-531) via the `metrics` crate.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Bounded `tokio::mpsc` instead of the polling `PacketInfoQueue` on the IO pool | One less thread and one less queue poll per exported packet | low | Checklist item 3: the queue thread exists only to serialize WebSocket sends; a channel to the connection task does the same (docs/10#2 S3) |
| Clone the audio payload once into the serializer input instead of routing pooled `PacketInfo` clones through the queue | Removes a packet-buffer round trip per exported packet | medium | Checklist items 1-2: the exporter needs only the audio fields, not the buffer; must keep pool discipline on the main path (docs/10#2 S1) |

The exporter path is per-packet for audio but gated by `wants`; at 10x scale the 1024-slot queue and the single WebSocket connection are the first bottlenecks (checklist item 5).

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt` (worklist `test_of` this file). It drives `handleIncomingMessage` without a socket (Exporter.kt:214) and covers the event dispatch and ping state. Fixtures: `mediajson/` samples of each event type (`start`, `stop` with and without timestamp, `media`, `transcription-result`, `ping`, `pong`, `sources`, `info`, `session-end`) so the Rust event parser accepts the same shapes. Risk medium per docs/11 section 3.1 rule 4: the fixtures above satisfy it.

## Open questions

- Whether the peer requires a specific close code or `SessionEndEvent` ordering on shutdown for re-record correctness. Resolve against the jibri/recorder side of the `mediajson` protocol (unverified in this tree).
