---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java
lang: java
loc: 137
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
---

## Purpose

`TranscriptionService` is the speech-to-text provider interface. It declares two capability modes, audio-fragment and continuous-stream transcription, plus the streaming session that carries one participant's audio and delivers results.

## In the system

`AbstractTranscriptionService` is the partial base for the real backends: Google Cloud, Oracle, Vosk, Whisper (AbstractTranscriptionService record). `Transcriber` rejects services without stream support in its constructor and requires `supportsStreamRecognition` (Transcriber.java:208-212). `TranscriptionGatewaySession` refuses to join and leaves the room when `isConfiguredProperly` is false (TranscriptionGatewaySession.java:212-220). `Participant` keys its sessions by language when the service enables routing (Participant.java:348-356).

## Behavior notes

1. Fragment mode: `supportsFragmentTranscription` gates `sendSingleRequest(request, consumer)`; the interface expects 15 to 60 second fragments and defines `UnsupportedOperationException` as the wrong-mode error (TranscriptionService.java:22-57).
2. Stream mode: `supportsStreamRecognition` gates `initStreamingSession(participant)`, which returns a per-participant `StreamingRecognitionSession` (TranscriptionService.java:59-94).
3. `supportsLanguageRouting` lets a service redirect audio by language; `Participant.getLanguageKey` returns the participant's source language when true and `"global"` otherwise, and that key selects the session (TranscriptionService.java:68-73; Participant.java:348-356).
4. `StreamingRecognitionSession` takes `TranscriptionRequest`s, ends gracefully while draining pending audio, reports `ended()`, and accepts multiple `TranscriptionListener`s for results (TranscriptionService.java:96-136). The audio format and locale must not change mid-session (TranscriptionService.java:96-102).
5. `isConfiguredProperly` is the startup gate; a false value produces a warning, a room message, and a leave (TranscriptionService.java:89-94; TranscriptionGatewaySession.java:212-220).

## Rust design

`trait TranscriptionService: Send + Sync` with `fn supports_fragment(&self) -> bool`, `fn supports_stream(&self) -> bool`, `fn supports_language_routing(&self) -> bool`, `fn is_configured(&self) -> bool`, `async fn send_single(...)`, and `fn init_streaming_session(&self, participant) -> Result<Box<dyn StreamingRecognitionSession>>`. `StreamingRecognitionSession` becomes an async trait: `send_request(TranscriptionRequest)`, `end()`, `fn ended() -> bool`, `add_listener` replaced by a results `mpsc` receiver per session, since multiple listeners already fan out inside `Transcriber`. The wrong-mode call of fact 1 returns a typed `Unsupported` error, and fact 4's no-format-change contract stays a documented invariant the port does not enforce.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Interface only; per-call costs live in the backend records (`GoogleCloudTranscriptionService`, `OracleTranscriptionService`). Checklist (docs/10#5): no allocations, locks, or syscalls of its own; at 10x, backends dominate. No packet-path technique applies.

## Tests and fixtures

No upstream test targets this interface; the port-level contract tests reuse fixture `sip/transcription-session/` from the `Transcriber` record: wrong-mode calls return `Unsupported` (fact 1), `ended()` flips only after `end()` (fact 4), routing key selection matches fact 3.

## Open questions

none.
