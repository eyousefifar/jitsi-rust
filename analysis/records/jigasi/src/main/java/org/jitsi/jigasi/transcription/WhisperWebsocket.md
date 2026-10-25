---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java
lang: java
loc: 559
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-si-003]
touchpoints: ["whisper-ws"]
rust_crates: [tokio, tokio-tungstenite, serde_json, tracing, uuid]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/whisper-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/metrics/JigasiMetricsContainer.java]]"
---
## Purpose

`WhisperWebsocket` owns the room-wide websocket to the Whisper streaming server: connect with retry and JWT auth, multiplex every participant's audio over one connection, parse results back per participant, and reconnect on drops while the room is live.

## In the system

`WhisperTranscriptionService.WhisperWebsocketStreamingSession` creates it once per room (keyed by `CallContext`) and delegates `sendRequest`, `addListener`, `end`, `ended` (jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java:156-207). Participant state (the `Participant` objects, their listeners, per-utterance start instants and UUIDs) lives in four `ConcurrentHashMap`s here (jigasi:.../transcription/WhisperWebsocket.java:51-57). Counters land in `Statistics` via `JigasiMetricsContainer` (jigasi:.../transcription/WhisperWebsocket.java:230, 249, 274, 417, 504, 514).

## Behavior notes

1. Static config read once at class load: `...whisper.jwt_audience` (default `jitsi`), `...whisper.private_key`, `...whisper.private_key_name` (both default empty, and empty disables the JWT with a warning), `...whisper.websocket_url` (default `ws://localhost:8000/ws`, trailing slash stripped) (jigasi:.../transcription/WhisperWebsocket.java:70-91, 126-152).
2. The connect URL is `<config-url>/<connectionId>` with a fresh UUID per `WhisperWebsocket` instance (jigasi:.../transcription/WhisperWebsocket.java:112, 170-177).
3. `connect()` runs on the shared `jigasi-whisper-ws` pool so Smack threads never block (jigasi:.../transcription/WhisperWebsocket.java:157, 182-185). `connectInternal` retries up to 3 times with 1.5x exponential backoff from 1 s, sets `Authorization: Bearer <ASAP token>` when keys exist, uses a 15 s connection timeout and a 300 s idle timeout, and counts each failure plus one final failure in `total_transcriber_connection_errors` (jigasi:.../transcription/WhisperWebsocket.java:191-252).
4. `reconnect()` guards with `reconnecting && !isRunning()`, bumps `total_transcriber_connection_retries`, stops the old client, and reconnects on the pool (jigasi:.../transcription/WhisperWebsocket.java:266-282).
5. `onClose` reconnects while the room is running when the session is closed or the code is abnormal (1001-1999); otherwise it nulls the session and all four maps and stops the client (jigasi:.../transcription/WhisperWebsocket.java:284-308). `isRunning` means the participants map is non-null and non-empty (jigasi:.../transcription/WhisperWebsocket.java:555-558).
6. Result protocol: each message is `{"type": "final"|..., "participant_id", "text", "variance"}`; `type == "final"` marks it final, `variance` becomes the result confidence (jigasi:.../transcription/WhisperWebsocket.java:345-361).
7. Per-participant utterance state: the first result for a participant mints a start `Instant` and a time-based UUID (`Generators.timeBasedReorderedGenerator`), reused across partials; both are removed after a final (jigasi:.../transcription/WhisperWebsocket.java:367-377, 403-407).
8. Each `TranscriptionResult` carries the real `Participant` object, the utterance UUID, the utterance start time, the interim flag, `getLanguage` (translation language, else source language), the variance, and one alternative (jigasi:.../transcription/WhisperWebsocket.java:392-400, 422-438).
9. Audio payload: 60-byte header `participantId|language` concatenated with raw audio bytes; `buildPayload` then allocates a second 60-byte buffer — both are live (header filled at :442-446 and copied into fullPayload); the optimization is one buffer + one copy, not removing a dead allocation (jigasi:.../transcription/WhisperWebsocket.java:440-449). Header longer than 60 bytes would throw `BufferOverflowException`; `getBytes()` uses the platform charset.
10. `sendAudio` registers the participant if new (under the instance monitor), and on a closed socket bumps `total_transcriber_send_errors` and triggers reconnect instead of sending (jigasi:.../transcription/WhisperWebsocket.java:495-518).
11. `disconnectParticipantInternal` removes the participant's state under the instance monitor; when the last participant leaves it sends the 1-byte EOF, disconnects, and reports true (jigasi:.../transcription/WhisperWebsocket.java:96, 456-493).
12. Bug surface: `onClose` sets the four maps to null (fact 5) while `sendAudio`/`onMessage` read them without synchronization, so a close racing a send can NPE; `participantListeners.get(participantId)` in `addListener` can also NPE on a removed participant (jigasi:.../transcription/WhisperWebsocket.java:301-305, 532-537).
13. Mixed synchronization: some paths use `ConcurrentHashMap`s, others `synchronized(this)` (facts 10-11), and `onClose`/`reconnect` are synchronized methods (jigasi:.../transcription/WhisperWebsocket.java:266, 285).

## Rust design

`WhisperConnection` actor task in `crates/sip/src/transcription/whisper.rs` (one per room). Commands on one mpsc channel: `AddParticipant { id, handle }`, `AddListener`, `Audio { id, bytes, lang }`, `Disconnect { id, reply }`, `WsMessage(Incoming)`, `WsClosed { code, reason }`. The actor owns `participants: HashMap<String, ParticipantHandle>`, `listeners: HashMap<String, Vec<Listener>>`, and per-participant `utterance: Option<{ start: Instant, id: Uuid }>` replacing the two maps of fact 7. The connect/retry loop of fact 3 becomes a `tokio::select`-driven state machine `enum ConnState { Connecting { attempt, next_backoff }, Open, Closed }` with the same 3-attempt/1.5x backoff and ASAP bearer header. The websocket sink and reader split into two tasks feeding the actor, so a 300 s idle timeout and reconnects (facts 3-5) never block audio enqueues. Payload framing of fact 9 ports exactly (header `id|lang`, 60-byte pad) because the server parses it — but write it as explicit bytes with fixed header width and UTF-8, dropping the dead allocation. Fix fact 12 by construction: the actor serializes map access. Wire parity: URL path suffix, auth header, payload header, message JSON keys, 1-byte EOF must match the fixture.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Actor-owned state instead of 4 concurrent maps plus `synchronized` blocks | Per-frame cost drops to one channel send; no monitor contention between audio path and lifecycle | low | Checklist item 3 (docs/10#5): every `sendAudio` takes the instance monitor in `addParticipantIfNotExists` (fact 10) while disconnect holds it (fact 11); under 20 ms flushes this contends with lifecycle ops |
| Preallocate one payload buffer per frame (header + audio) | Single buffer + single copy instead of two allocations and two copies of fact 9 and the extra copy | low | Checklist item 1: `buildPayload` allocates two buffers and copies twice per frame (fact 9); one `BytesMut` halves it |

Checklist (docs/10#5): 1. two buffer allocations per frame upstream; one after the table. 2. two copies upstream (into header buffer, into payload); one after. 3. monitor per frame upstream; channel send after. 4. one socket per room both ways. 5. at 10x participants per room, upstream contention on `this` grows; the actor serializes without blocking senders. 6. no S1-S9 applies; network client.

## Tests and fixtures

No upstream unit test. Required before the port passes (risk:high gate): fixture `sip/whisper-ws/` — full recorded session per fact order: handshake URL with connection-id suffix and optional bearer header (facts 2-3), binary frames with `id|lang` header (fact 9), partial and final replies keyed by `participant_id` (facts 6-8), forced-close mid-session triggering one reconnect (facts 4-5), last-participant EOF close (fact 11). Port-level tests: retry budget and backoff (fact 3), reconnect suppression after room end (fact 5), utterance UUID minting and clearing (fact 7), send on closed socket drops and counts (fact 10), last-leave disconnect (fact 11).

## Open questions

1. The exact server expectations for the 60-byte header (padding after `|lang`? UTF-8?) are `unverified`; resolve by capturing real traffic into the fixture. blocked: capturing real traffic into the fixture — not answerable statically in this pass
2. Whether `variance` can arrive as a JSON integer on some server versions; upstream's `(double)` cast would throw a `ClassCastException`. Resolve by fuzzing the fixture parser with integer variance. blocked: fuzzing the fixture parser with integer variance — not answerable statically in this pass
3. Confirm the ASAP token shape from `org.jitsi.jigasi.util.Util.generateAsapToken` when writing the `util/Util.java` record; the JWT content is `unverified` here. blocked: not answerable from the corpus; needs port-time verification

## 