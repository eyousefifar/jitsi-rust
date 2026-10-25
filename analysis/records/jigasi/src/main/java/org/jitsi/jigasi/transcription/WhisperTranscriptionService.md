---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java
lang: java
loc: 209
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-003]
touchpoints: ["whisper-ws"]
rust_crates: [tokio, tokio-tungstenite, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/whisper-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
---
## Purpose

`WhisperTranscriptionService` adapts jigasi's transcription interface to a custom Whisper streaming server. Its sessions are thin handles: the real websocket lifecycle lives in `WhisperWebsocket`, which is shared per room through the `CallContext`.

## In the system

`Transcriber` creates one `WhisperWebsocketStreamingSession` per participant through `initStreamingSession` and takes the mixer media device from this service (jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java:87-105; media device at 47-56; caller jigasi:.../transcription/Transcriber.java:792-795). `Participant` calls `sendRequest` per audio flush and `end` at finish (pattern shared with the `OracleTranscriptionService` record, jigasi:.../transcription/Participant.java:698-738). `AbstractTranscriptionService` is the parent class.

## Behavior notes

1. Media device: lazy `TranscribingAudioMixerMediaDevice` over `PCMAudioSilenceMediaDevice`, forcing 16 kHz PCM into the path (jigasi:.../transcription/WhisperTranscriptionService.java:47-56).
2. `disableSilenceFilter` returns true, so Whisper is the one service that never silences audio before sending (jigasi:.../transcription/WhisperTranscriptionService.java:58-62; default at AbstractTranscriptionService.java:47-50).
3. `isConfiguredProperly` is always true; language routing is unsupported (jigasi:.../transcription/WhisperTranscriptionService.java:67-77).
4. Single requests log a warning and do nothing (jigasi:.../transcription/WhisperTranscriptionService.java:79-84).
5. Session construction derives `participantId` from the second segment of the debug name, reads the room name (stored but unused), and reuses or creates the room-wide `WhisperWebsocket` via the `CallContext` data key `whisper_ws_connection` (jigasi:.../transcription/WhisperTranscriptionService.java:45, 140-172).
6. `transcriptionTag` defaults to `"en-US"` and is set to the participant's source language when null (jigasi:.../transcription/WhisperTranscriptionService.java:94-97, 134).
7. `sendRequest` on an ended socket bumps `total_transcriber_connection_errors` and drops the buffer; send failures bump `total_transcriber_send_errors` (jigasi:.../transcription/WhisperTranscriptionService.java:174-192).
8. Session creation failure bumps `total_transcriber_session_creation_errors` and throws `UnsupportedOperationException` (jigasi:.../transcription/WhisperTranscriptionService.java:100-104).
9. `end` disconnects this participant from the shared socket; `ended` delegates to it (jigasi:.../transcription/WhisperTranscriptionService.java:199-207).

## Rust design

`WhisperTranscriptionService` in `crates/sip/src/transcription/whisper.rs` becomes a factory plus a per-room socket registry. The `CallContext` data-key sharing of fact 5 becomes a `DashMap<RoomId, Weak<WhisperConnection>>` in the service (or a slot on the session context struct); a dead `Weak` recreates the connection, matching `getConnection` semantics. The session handle is a struct over the shared connection holding `participant_id` and `tag`. Stats of facts 7-8 go through the `Statistics` port's counters with identical names. Silence-filter disable (fact 2) and the mixer device (fact 1) must port as-is because they change what audio reaches the engine — behavior-visible in transcripts.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the per-room shared socket (upstream design) and make `sendAudio` a lock-free enqueue | Per-frame cost is one channel send instead of map lookups under `synchronized` | low | Checklist item 3 (docs/10#5): upstream takes the connection's monitor in `addParticipantIfNotExists` and in disconnect on the shared socket path (WhisperWebsocket.java:520-530, 461-493); the actor removes it from the frame path |

Checklist (docs/10#5): 1. one wrapper allocation per flush upstream; the port can pass `Bytes` through. 2. one copy into the 60-byte-header payload upstream (WhisperWebsocket.java:440-449); same in port. 3. locks per frame upstream, removed per the table. 4. one socket per room, already amortized. 5. at 10x speakers per room the shared socket serializes sends; that is upstream's intended design and the server-side constraint. 6. no S1-S9 technique applies.

## Tests and fixtures

No upstream unit test. Required before the port passes: fixture `sip/whisper-ws/` — recorded Whisper server session: URL with connection id, `Authorization: Bearer` header when configured, binary frames with the `participantId|lang` header, replies `{"type": "partial"|"final", "participant_id", "text", "variance"}`, the 1-byte EOF close. Port-level tests: connection reuse across two participants in one room (fact 5), ended-socket drop with counter (fact 7), participant removal closing the room socket on the last leave (WhisperWebsocket behavior, its record).

## Open questions

1. `roomId` is assigned but never read in the session (jigasi:.../transcription/WhisperTranscriptionService.java:147-148); confirm it is dead code before dropping it in the port. blocked: not answerable from the corpus; needs port-time verification
2. Whether multiple rooms may share one Whisper server URL; upstream keys sharing by `CallContext`, so two rooms open two sockets. Resolve by checking `CallContext` lifetime in the gateway session. blocked: checking `callcontext` lifetime in the gateway session — not answerable statically in this pass

## 