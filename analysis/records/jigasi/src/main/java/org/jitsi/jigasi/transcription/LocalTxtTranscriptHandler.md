---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java
lang: java
loc: 476
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/transcript-txt/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
---
## Purpose

`LocalTxtTranscriptHandler` is the plain-text transcript publisher. Live, it posts each final result to the MUC room as `<name>: <text>`. At session end, its formatter renders the stored `Transcript` into an 80-column text file and saves it under the transcript directory.

## In the system

`TranscriptHandler` builds one per gateway and registers its publish promises; `TranscriptionGatewaySession` calls `publish(jvbConference, result)` for every result and `promise.publish(transcript)` at stop (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java:84, jigasi:.../TranscriptionGatewaySession.java:227-258, 291-299). It extends `AbstractTranscriptPublisher<String>`, which supplies the config keys for directory, base url, and post-publish scripts (jigasi:.../transcription/AbstractTranscriptPublisher.java:42-150).

## Behavior notes

1. Live publish drops interim results and sends `name + ": " + transcription` from the first alternative through `jvbConference.sendMessageToRoom` (jigasi:.../transcription/LocalTxtTranscriptHandler.java:182-195).
2. Translated results are deliberately not sent to the room (jigasi:.../transcription/LocalTxtTranscriptHandler.java:203-210).
3. All timestamps render in UTC through localized medium date/time formatters (jigasi:.../transcription/LocalTxtTranscriptHandler.java:149-173).
4. Header: two templates, with or without room name; lists initial participants tab-indented; ends with an 80-character `_` delimiter line (jigasi:.../transcription/LocalTxtTranscriptHandler.java:80-96, 278-313, 65-69).
5. Footer: delimiter, blank line, `End of transcript at <time>` (jigasi:.../transcription/LocalTxtTranscriptHandler.java:103-104, 327-333).
6. Speech lines: `<hh:mm:ss> <name>: <text>`, wrapped so no line exceeds 80 characters, with continuation lines indented by the prefix width; the wrap algorithm assumes no single word exceeds the limit (jigasi:.../transcription/LocalTxtTranscriptHandler.java:112-119, 225-240, 348-410).
7. Join/leave/raise-hand lines: `<time> <name> joined the conference` / `left the conference` / `raised their hand` (jigasi:.../transcription/LocalTxtTranscriptHandler.java:127-146, 242-268).
8. Event order: `BaseFormatter.finish` takes `getSortedEvents()`, which sorts by timestamp; the locally computed `sortedKeys` at 429-431 is dead code (jigasi:.../transcription/LocalTxtTranscriptHandler.java:419-441, jigasi:.../transcription/AbstractTranscriptPublisher.java:600-609).
9. `TxtPublishPromise.doPublish` renders the transcript and saves it via `saveTranscriptStringToFile(getDirPath(), fileName)` with a `transcript-<timestamp>.txt` name (jigasi:.../transcription/LocalTxtTranscriptHandler.java:444-475). The directory default is `/var/lib/jigasi/transcripts`, key `org.jitsi.jigasi.transcription.DIRECTORY` (jigasi:.../transcription/AbstractTranscriptPublisher.java:114-117).
10. `getDescription` advertises where the file will land; the session appends it to the welcome message when the promise `hasDescription` (jigasi:.../transcription/LocalTxtTranscriptHandler.java:469-474, jigasi:.../TranscriptionGatewaySession.java:237-249).

## Rust design

`struct LocalTxtPublisher` in `crates/sip/src/transcription/publish.rs`. Two functions, not objects: `live_line(result) -> Option<String>` for the room message and `render(transcript: &Transcript) -> String` for the file, both pure and trivially testable. Keep the exact templates, delimiter, 80-column wrap, and UTC formatting of facts 3-7; operators diff these files. Timestamps: store `SystemTime` in events, format with a fixed UTC formatter (no locale dependence — a deliberate, observable-format-safe deviation from the localized formatter, since the current output already varies by JVM locale; pin the canonical form in the fixture). File write and the room message go through the session's `JvbConference` message channel; the save path keeps the directory config and filename scheme (fact 9). Fix the dead-code sort of fact 8 by sorting once in `render`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Render into a pre-sized `String` and write once | One write syscall per transcript instead of builder growth plus separate save | low | Checklist item 1/4 (docs/10#5): rendering is once per session, so this is hygiene; the 80-column splitter allocates per token upstream (fact 6) |

Checklist (docs/10#5): 1. per-session allocations only. 2. one serialization pass. 3. no locks; publish runs on the session callback thread upstream. 4. one file write. 5. at 10x sessions: disk IO and the directory dominate, not this code. 6. none of S1-S9 applies.

## Tests and fixtures

No upstream unit test exists for this handler. Required: fixture `sip/transcript-txt/` — one rendered `.txt` transcript (header with room name, wrapped speech lines over 80 chars, join/leave/raise lines, footer) as the golden file. Port-level tests: interim drop (fact 1), wrap indentation (fact 6), sorted event order (fact 8), filename scheme (fact 9).

## Open questions

1. `saveTranscriptStringToFile` and `generateHardToGuessTimeString` live in `AbstractTranscriptPublisher`; their exact file-creation semantics (permissions, collision behavior) are `unverified` here and belong to that record. blocked: needs live capture or deployment survey — not statically answerable
2. Whether the welcome-message advertisement depends on `ADVERTISE_URL` config (jigasi:.../transcription/AbstractTranscriptPublisher.java:118-121); resolve in the `AbstractTranscriptPublisher` record. blocked: not answerable from the corpus; needs port-time verification

## 