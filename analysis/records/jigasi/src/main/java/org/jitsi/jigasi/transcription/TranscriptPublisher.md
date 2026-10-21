---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java
lang: java
loc: 80
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java]]"
---

## Purpose

`TranscriptPublisher` is the interface for saving a final `Transcript` to a location of choice. Each publisher hands out a `Promise` that describes the destination, optionally records conference audio, and performs the save once.

## In the system

Implementers are the `AbstractTranscriptPublisher` subclasses `LocalJsonTranscriptHandler` and `LocalTxtTranscriptHandler` (AbstractTranscriptPublisher.java:40-43). `TranscriptHandler.getTranscriptPublishPromises` collects one promise per registered publisher (TranscriptHandler.java:174-183). `TranscriptionGatewaySession` appends those promises on room join, appends promise descriptions to the welcome message, and calls `maybeStartRecording(transcriber.getMediaDevice())` (TranscriptionGatewaySession.java:242-250).

## Behavior notes

1. `getPublishPromise` returns a fresh `Promise` per transcript (TranscriptPublisher.java:27-35).
2. `Promise.hasDescription`/`getDescription` advertise the destination before publishing; the description lands in the room welcome message (TranscriptPublisher.java:41-57; TranscriptionGatewaySession.java:244-254).
3. `Promise.publish(Transcript)` is documented once-only (TranscriptPublisher.java:59-65); the base implementation enforces it with a `published` flag in a `synchronized` method, then stops the audio recorder, runs `doPublish`, and executes the configured post-scripts (AbstractTranscriptPublisher.java:706-725, 750-773).
4. `Promise.maybeStartRecording(MediaDevice)` starts a `Recorder` on the given device only when `org.jitsi.jigasi.transcription.RECORD_AUDIO` is on, otherwise it does nothing (TranscriptPublisher.java:67-78; AbstractTranscriptPublisher.java:673-700).
5. The promise also carries the file layout: a hard-to-guess per-transcript directory name, and a formatted file name per publisher (AbstractTranscriptPublisher.java:162-175, 623-667; LocalJsonTranscriptHandler.java:517-550).

## Rust design

Port as a `TranscriptPublisher` trait with `fn publish_promise(&self) -> Box<dyn TranscriptPublishPromise>`; the promise trait has `description()`, `maybe_start_recording(device)`, and `publish_once(transcript)` where once-only semantics become an `Option`-consuming `publish(self, ...)` or an internal atomic flag matching fact 3. Audio recording of fact 4 ports behind the recorder crate boundary in `crates/recorder`; the interface stays identical so the session code does not change shape.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. This is a lifecycle interface; it runs once per conference. Checklist (docs/10#5): 1-4. no per-message work, locks, or syscalls here. 5. at 10x conferences, cost stays in the implementers' `publish`. 6. no technique applies.

## Tests and fixtures

No upstream test targets this interface; reuse fixture `sip/transcription-session/` from the `Transcriber` record. Port-level tests: double-publish is a no-op (fact 3), description suppressed when advertise URL is off (fact 2), recording no-op when disabled (fact 4).

## Open questions

none.
