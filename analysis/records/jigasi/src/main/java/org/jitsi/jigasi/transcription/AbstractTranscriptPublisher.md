---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java
lang: java
loc: 776
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-005]
touchpoints: []
rust_crates: [tokio, serde_json, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["transcripts/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
---
## Purpose

`AbstractTranscriptPublisher` is the template for turning a finished `Transcript` into a published artifact: a formatted file in a per-session directory, an optional WAV recording next to it, and optional post-publish scripts. It owns all storage, config, and lifecycle plumbing so subclasses only format events.

## In the system

Two concrete publishers exist: `LocalJsonTranscriptHandler` (T = JSON object, jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java:56) and `LocalTxtTranscriptHandler` (T = String, jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java:33), both created by `TranscriptHandler` per config flags (jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java:19-40). `Transcript` is the visitor: `getTranscript(publisher)` runs the whole fluent feed (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java:316-328). `TranscriptionGatewaySession` collects the promises at session start, appends each `getDescription` to the welcome message when `hasDescription`, starts recording on the transcriber's media device, and calls `publish` once the JVB call ends (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:242-260, 295-298).

## Behavior notes

1. Config surface, all read lazily from the config service (AbstractTranscriptPublisher.java:48-148, 258-355): `org.jitsi.jigasi.transcription.DIRECTORY` (default `/var/lib/jigasi/transcripts`), `BASE_URL` (default `http://localhost/`), `ADVERTISE_URL` (default false), `RECORD_AUDIO` (default false), `RECORD_AUDIO_FORMAT` (default `wav`), `EXECUTE_SCRIPTS` (default false), `SCRIPTS_TO_EXECUTE_LIST` (default one example script) split by `SCRIPTS_TO_EXECUTE_LIST_SEPARATOR` (default `,`).
2. The formatter feed is type-filtered: `speechEvents` formats only SPEECH events, `joinEvents` only JOIN, `leaveEvents` only LEAVE, `raiseHandEvents` only RAISE_HAND, into a `Map<TranscriptEvent, T>` (AbstractTranscriptPublisher.java:500-572).
3. `getSortedEvents` sorts the event keys by timestamp (`TranscriptEvent.compareTo` compares `Instant`s, TranscriptEvent.java:140-143) and returns the formatted values in order (AbstractTranscriptPublisher.java:600-613).
4. `BasePromise` gets a unique directory name per promise: `<timestamp>_<uuid>` from `generateHardToGuessTimeString` (AbstractTranscriptPublisher.java:162-175, 634).
5. `publish` is idempotent and synchronized: the first call wins, stops the recorder if one runs, runs `doPublish`, then executes scripts (AbstractTranscriptPublisher.java:706-725).
6. `maybeStartRecording`, when `RECORD_AUDIO` is on, pre-creates `<dir>/<dirName>`, generates an audio file name with the configured extension, and starts a LibJitsi `Recorder` on the given media device (AbstractTranscriptPublisher.java:673-700).
7. `maybeExecuteBashScripts` runs each configured script as `<scriptPath> <absDirPath>` via `ProcessBuilder` and does not wait for completion (AbstractTranscriptPublisher.java:750-773).
8. `saveTranscriptStringToFile` writes UTF-8 into `<logDir>/<dirName>/<fileName>`, failing soft with warnings when a directory cannot be made or a plain file blocks the path (AbstractTranscriptPublisher.java:185-250).
9. `hasDescription` is exactly `advertiseURL` (AbstractTranscriptPublisher.java:651-655); the session concatenates descriptions into one MUC welcome message (TranscriptionGatewaySession.java:246-258).

## Rust design

A `TranscriptPublisher` trait with an associated `Output` type replaces the generic class: `fn format_speech_event(&self, e: &SpeechEvent) -> Self::Output` plus join/leave/raise-hand variants and `finish`. A `TranscriptEventLog` (the `Transcript` record's event store) drives one `Formatter` struct through the same feed; the sort of fact 3 stays a timestamp sort over owned events.

`Promise` becomes a `TranscriptPublishJob` struct in the session: `dir_name` generated once with the same `<timestamp>_<uuid>` shape (fact 4), a `published: AtomicBool` gate for idempotency (fact 5), an optional recording handle, and a `tokio::spawn` for `do_publish` plus the script runner of fact 7 (`tokio::process::Command`, fire-and-forget like upstream). File writes use `std::fs` with the same soft-fail warnings (fact 8). The WAV recorder maps to a mixer tap in the `sip` crate's transcriber audio path; `Transcriber`'s media device is the source, defined in that record.

The script execution of fact 7 is an upstream extension point that keeps working unchanged in Rust since it shells out; keep it behind the same config keys.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist (docs/10#5): this code runs once per session end, not per message; one directory creation, one file write, and N script spawns per transcript. The HashMap of fact 2 could be a Vec, but at transcript sizes (thousands of events) the difference is noise. No data-path technique applies.

## Tests and fixtures

Reason tests_to_port is empty for this abstract class; the concrete publishers carry the format tests. Required fixture (`transcripts/`): one sample `Transcript` event dump (JSON of start/end/join/leave/speech/raise-hand events) that both publishers format, plus the golden JSON and TXT outputs to pin ordering of fact 3. Port-level tests: publish idempotency (fact 5), event-type filtering (fact 2), directory collision soft-fail (fact 8), dir-name uniqueness shape (fact 4).

## Open questions

1. `Recorder.start(format, path)` output for non-wav formats is whatever libjitsi supports; only wav is documented upstream (AbstractTranscriptPublisher.java:76-77). The Rust port can hard-require wav and reject others; confirm no deployment uses a different `RECORD_AUDIO_FORMAT`. blocked: needs live capture or deployment survey — not statically answerable
2. Whether the welcome message URL format produced by `LocalJsonTranscriptHandler.getDescription` (built from `BASE_URL` + dir name) is consumed by any stock client UI or purely informational; check jitsi-meet's welcome-message handling before freezing the format. blocked: needs live capture or deployment survey — not statically answerable

## 