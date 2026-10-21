---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java
lang: java
loc: 291
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
---

## Purpose

`TranscriptHandler` is the publisher registry for one transcription gateway. It assembles the configured `TranscriptionResultPublisher`s and `TranscriptPublisher`s once and fans every result and final transcript out to them.

## In the system

`TranscriptionGateway` creates one handler per gateway (TranscriptionGateway.java:84). `TranscriptionGatewaySession` receives it in the constructor (TranscriptionGatewaySession.java:141-149), reads publish promises and starts recording on room join (TranscriptionGatewaySession.java:242-250), registers `TranscriptionEventListener` publishers with the transcriber (TranscriptionGatewaySession.java:222-228), and calls `publishTranscriptionResult`/`publishTranslationResult` for every incoming result (TranscriptionGatewaySession.java:483-487, 733-745).

## Behavior notes

1. The constructor always builds `LocalJsonTranscriptHandler` and `LocalTxtTranscriptHandler` and conditionally registers them, then optionally a `RemotePublisherTranscriptionHandler` from a URL list (TranscriptHandler.java:104-132).
2. Config keys (TranscriptHandler.java:37-61) with defaults (TranscriptHandler.java:67-84): `org.jitsi.jigasi.transcription.SAVE_JSON` false, `...SAVE_TXT` false, `...SEND_JSON` true, `...SEND_TXT` false; `...SEND_JSON_REMOTE_URLS` unset means no remote publisher. All read through `JigasiBundleActivator.getConfigurationService()` (TranscriptHandler.java:242-290).
3. `publishTranscriptionResult` and `publishTranslationResult` loop over `resultPublishers` in list order, synchronously on the caller thread (TranscriptHandler.java:141-164). That caller is the transcriber's notify path.
4. `getTranscriptPublishPromises` builds one `Promise` per registered `TranscriptPublisher` (TranscriptHandler.java:174-183); the session appends them to `finalTranscriptPromises` on join and calls `maybeStartRecording` on each (TranscriptionGatewaySession.java:242-250).
5. `getTranscriptResultPublishers` returns the live list, not a copy (TranscriptHandler.java:191-194); the session iterates it to register event listeners (TranscriptionGatewaySession.java:222-228).
6. `add`/`remove` mutate two `LinkedList`s with no synchronization (TranscriptHandler.java:90-97, 201-235). Registration happens at construction; no caller of `remove` exists in `src/main/java`, so removal is dead code (`unverified` outside this repo).

## Rust design

One `TranscriptHandlers` struct per gateway: `result_publishers: Vec<Box<dyn TranscriptionResultPublisher>>` and `transcript_publishers: Vec<Box<dyn TranscriptPublisher>>`, built once from config flags that mirror fact 2's names and defaults. `publish` loops in order; each publisher enqueues its own output (the JSON publisher's send already lands on the XMPP send queue, JvbConference.java:2436-2439), so the loop stays off the async hot path. The live-list exposure of fact 5 becomes a registration callback at construction time: the port registers event listeners when it builds the handler, not by walking a mutable list later.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. The fan-out is control code over at most three publishers (fact 1). Checklist (docs/10#5): 1-2. no per-message allocation here; publishers own their serialization. 3. no locks; the unsynchronized lists of fact 6 are construction-time only in practice. 4. no syscalls. 5. at 10x, publisher count is constant; cost stays in the publishers. 6. no technique applies.

## Tests and fixtures

No upstream test targets this class; reuse the fixture `sip/transcription-session/` from the `Transcriber` record. Port-level tests: config assembly table (facts 1-2: each flag alone, both, remote URL set), fan-out order (fact 3), promise collection count (fact 4).

## Open questions

none.
