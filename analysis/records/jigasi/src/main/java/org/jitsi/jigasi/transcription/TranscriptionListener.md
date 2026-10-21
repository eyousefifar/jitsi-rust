---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java
lang: java
loc: 60
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java]]"
---

## Purpose

`TranscriptionListener` receives the output of a transcription: each new `TranscriptionResult`, plus the completed and failed terminal notifications. It is the fan-out edge of the `Transcriber`.

## In the system

`Transcriber` keeps an `ArrayList<TranscriptionListener>`, registers the `Transcript` and the `TranslationManager` itself, and notifies listeners on every result, on completion, and on failure (Transcriber.java:143, 214-222, 541-546, 628-631, 823, 852-858). Implementers: `Transcript` (stores final results; `completed` and `failed` are no-ops, Transcript.java:130-145), `TranscriptionGatewaySession` (sends each result to the room, TranscriptionGatewaySession.java:483-487), and `TranslationManager` (translates final results, TranslationManager.java:179-197). Backends register listeners on their streaming sessions through the same interface (TranscriptionService.java:129-135; GoogleCloudTranscriptionService record).

## Behavior notes

1. Three callbacks: `notify(TranscriptionResult)` per result, `completed()` when no more results come, and `failed(FailureReason)` for terminal errors (TranscriptionListener.java:27-47).
2. `FailureReason` has exactly one value, `RESOURCES_EXHAUSTED`, for a provider quota exhaustion (TranscriptionListener.java:49-59).
3. Callbacks run synchronously on the caller's thread; in the `Transcriber` this is the audio worker or the stop path, so one slow listener delays the others (Transcriber.java:852-858, 541-546).
4. The listener list is a plain `ArrayList` mutated without synchronization (Transcriber.java:143, 628-631).

## Rust design

`trait TranscriptionListener: Send` with the three methods of fact 1; `FailureReason` becomes a one-variant enum kept for parity so downstream messages can name the cause. Registration becomes a `tokio::sync::mpsc` of listener handles or direct trait-object calls from the `Transcriber` actor, which fixes facts 3 and 4: fan-out runs on the transcriber task, list mutation is serialized, and a slow listener cannot block audio because the actor can spawn per-listener delivery. The `TranscriptionGatewaySession` port keeps delivering each result to the room in arrival order.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Notification rate is per recognized segment, not per packet, and the port already moves fan-out onto the actor task by design. Checklist (docs/10#5): 1-2. one dispatch per listener per result. 3. the unsynchronized list and in-callback blocking of facts 3-4 are design items, addressed in Rust design. 4-6. no syscalls or applicable technique.

## Tests and fixtures

No upstream test targets this interface; fixture `sip/transcription-session/` from the `Transcriber` record covers the sequence. Port-level tests: result, completed, and failed each reach every listener exactly once (facts 1, 3); the failed reason carries `ResourcesExhausted` (fact 2).

## Open questions

none.
