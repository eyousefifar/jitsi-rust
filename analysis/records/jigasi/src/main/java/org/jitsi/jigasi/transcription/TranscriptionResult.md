---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java
lang: java
loc: 286
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [uuid, bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/json-transcript-messages/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java]]"
---

## Purpose

`TranscriptionResult` is the value object for one speech-to-text result. It carries the recognized alternatives, the owning participant, the interim-update identity, and the language and stability metadata that every consumer in the transcription stack reads.

## In the system

`GoogleCloudTranscriptionService` constructs results and their alternatives from API responses (GoogleCloudTranscriptionService.java:348-355, 1006-1013). `Transcriber.notify` fans each result out to all `TranscriptionListener`s (Transcriber.java:852-858). Consumers: `Transcript` stores final results only (Transcript.java:130-136), `TranslationManager` translates the first alternative (TranslationManager.java:157-160), `SpeechEvent` wraps it for the transcript (SpeechEvent record), and `LocalJsonTranscriptHandler` serializes it to the MUC message (LocalJsonTranscriptHandler.java:355-378).

## Behavior notes

1. Immutable core: `messageID` (UUID), `timeStamp` (instant when the audio started), `isInterim`, `language` (BCP-47 tag), and `stability`, whose 0.0 default is a sentinel meaning unset and which is only greater than 0 for interim results (TranscriptionResult.java:49-77, 146-160).
2. Interim contract: results that update the same speech share one `messageID`; a final result closes the sequence (TranscriptionResult.java:44-48).
3. Only two fields are mutable after construction: `alternatives` grows through `addAlternative`, and `participant` is replaceable through `setParticipant` (TranscriptionResult.java:41-42, 163-177, 258-276).
4. `getName` falls back to `Participant.UNKNOWN_NAME` when the participant is null (TranscriptionResult.java:184-189).
5. `toString` renders `name: [confidence] text` using only the first alternative (TranscriptionResult.java:243-256).
6. Three constructors accept one alternative, a collection, or none; null inputs are skipped (TranscriptionResult.java:91-133).

## Rust design

`struct TranscriptionResult { participant: Option<ParticipantHandle>, message_id: Uuid, timestamp: std::time::SystemTime, is_interim: bool, language: Option<String>, stability: f64, alternatives: Vec<TranscriptionAlternative> }`, built through a constructor that takes everything at once, which removes facts 3 and 6's mutability. `stability: f64` keeps the 0.0 sentinel of fact 1 so serialization parity holds. The fan-out passes `Arc<TranscriptionResult>` so the JSON publisher, the transcript, and the translation manager share one allocation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Checklist (docs/10#5): 1. one result object plus its alternative strings per recognized segment; irreducible at this layer. 2. no copies; the port shares by `Arc` like upstream shares by reference. 3. no locks. 4. no syscalls. 5. at 10x, cost stays in the services and serializers, not this struct. 6. no technique applies.

## Tests and fixtures

No upstream test targets this class; the golden messages of fixture `sip/json-transcript-messages/` (from the `LocalJsonTranscriptHandler` record) pin the observable fields. Port-level tests: null-participant name fallback (fact 4), first-alternative `toString` (fact 5), sentinel stability for final results (fact 1), shared `message_id` across interims (fact 2).

## Open questions

none.
