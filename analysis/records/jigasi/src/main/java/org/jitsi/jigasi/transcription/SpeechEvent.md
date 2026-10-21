---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java
lang: java
loc: 58
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcript-events/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
---

## Purpose

`SpeechEvent` is a `TranscriptEvent` of type SPEECH that wraps one final `TranscriptionResult`.

## In the system

Only `Transcript.notify` constructs it, for non-interim results after the transcript started (jigasi:.../transcription/Transcript.java:131-139). It is stored in `speechEvents` and passed to formatters, where `formatSpeechEvent` reads the wrapped result (jigasi:.../transcription/AbstractTranscriptPublisher.java:510-521, jigasi:.../transcription/LocalTxtTranscriptHandler.java:225-240).

## Behavior notes

1. The constructor derives timestamp and participant from the wrapped result and hardcodes type SPEECH (jigasi:.../transcription/SpeechEvent.java:41-45).
2. It adds no equality or ordering; it inherits the timestamp-only semantics of `TranscriptEvent` (jigasi:.../transcription/SpeechEvent.java:28-45, jigasi:.../transcription/TranscriptEvent.java:140-154).

## Rust design

A variant, not a subclass: fold into `TranscriptEvent` as `kind: Start|WillEnd|End|Join|Leave|RaiseHand|Speech { result: FinalResult }`, or keep `struct SpeechEvent` alongside if the result payload is large. Inheritance buys nothing here; the Java subclass exists only because the result holder needs the base fields. Keep `sip/transcript-events/` fixture parity: a speech event serializes through `LocalJsonTranscriptHandler` with the same keys as upstream.

## Performance opportunities

None applies. One small object per final utterance (docs/10#5 checklist item 1); not a hot path.

## Tests and fixtures

No upstream test exists. Cover it inside the `sip/transcript-events/` fixture: at least one final result and proof that interim results never become speech events (jigasi:.../transcription/Transcript.java:131-139).

## Open questions

None.
