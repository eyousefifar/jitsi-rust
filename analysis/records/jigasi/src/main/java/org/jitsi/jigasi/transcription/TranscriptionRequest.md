---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java
lang: java
loc: 112
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java]]"
---

## Purpose

`TranscriptionRequest` is the audio carrier passed from the transcriber into a speech-to-text service. It holds one audio fragment plus its sample format and spoken locale.

## In the system

`Participant.sendRequest` builds one per audio buffer on the transcriber executor thread, with the participant's `audioFormat` and `sourceLanguageLocale`, and passes it to its `StreamingRecognitionSession` (Participant.java:695-706). Services receive it through `TranscriptionService.sendSingleRequest` and `StreamingRecognitionSession.sendRequest` (TranscriptionService.java:51-57, 103-136); the Google backend reads it when building API requests (GoogleCloudTranscriptionService record).

## Behavior notes

1. Plain holder of three fields: `byte[] audio`, `AudioFormat format`, `Locale locale`; the constructor stores the array by reference (TranscriptionRequest.java:30-63).
2. `getDurationInMs` derives the duration from `format.computeDuration(audio.length)` and converts nanoseconds to milliseconds; it returns -1 when the format is null (TranscriptionRequest.java:65-80).
3. `getAudio` returns the internal array without a copy, so any caller can mutate the fragment in place (TranscriptionRequest.java:88-91).
4. The locale is expected to contain a language and a region at minimum (TranscriptionRequest.java:43-47); services forward it as the recognition language.

## Rust design

`struct TranscriptionRequest { audio: bytes::Bytes, format: AudioFormat, language_tag: String }`. `Bytes` keeps fact 3's zero-copy sharing but removes the mutation hazard with immutable, cheaply cloneable storage; the clone per hop replaces nothing upstream, because upstream never copies either. `AudioFormat` is the sample-rate, channel, sample-size triple the mixer already produces. The locale becomes the BCP-47 tag string that services serialize; `getDurationInMs` ports as `duration_ms(&self) -> Option<u64>` with the null-format case as `None`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Checklist (docs/10#5): 1. one request object per buffer; upstream already allocates exactly that (Participant.java:703-706). 2. zero copies upstream; the port preserves zero copies with `Bytes`. 3-4. no locks or syscalls here. 5. at 10x, request creation cost is linear in audio rate and unchanged. 6. no technique applies.

## Tests and fixtures

No upstream test targets this class; the request stream is part of fixture `sip/transcription-session/` from the `Transcriber` record. Port-level tests: duration computation from a known format and length (fact 2), `None` duration without a format (fact 2), immutable shared audio across two clones (fact 3).

## Open questions

none.
