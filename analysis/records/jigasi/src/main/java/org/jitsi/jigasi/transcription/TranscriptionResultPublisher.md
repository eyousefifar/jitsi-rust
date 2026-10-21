---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java
lang: java
loc: 45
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalTxtTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
---

## Purpose

`TranscriptionResultPublisher` is the interface for sending a live `TranscriptionResult` or `TranslationResult` to a conference room. It is the live-message twin of `TranscriptPublisher`, which handles the final transcript file.

## In the system

Implementers are `AbstractTranscriptPublisher` and its subclasses `LocalJsonTranscriptHandler`, `LocalTxtTranscriptHandler`, and `RemotePublisherTranscriptionHandler` (AbstractTranscriptPublisher.java:40-43). `TranscriptHandler.publishTranscriptionResult`/`publishTranslationResult` fan out to all registered implementers (TranscriptHandler.java:141-164). The session calls those from its `TranscriptionListener.notify` and translation `notify` (TranscriptionGatewaySession.java:483-498, 733-745). The publish target is `JvbConference.sendJsonMessage` (JvbConference.java:2436-2439).

## Behavior notes

1. Two methods: `publish(JvbConference, TranscriptionResult)` and `publish(JvbConference, TranslationResult)` (TranscriptionResultPublisher.java:28-45).
2. A publisher may also implement `TranscriptionEventListener`; the session registers such publishers with the transcriber so they see transcript lifecycle events (TranscriptionGatewaySession.java:222-228). `RemotePublisherTranscriptionHandler` does exactly this (RemotePublisherTranscriptionHandler.java:31-32).
3. The interface is synchronous and the fan-out runs on the transcriber notify path (TranscriptHandler.java:141-164); each implementer decides whether to enqueue or block. The JSON publisher enqueues onto the XMPP send queue and silently drops messages after the room is gone (JvbConference.java:2436-2466).

## Rust design

Port as `trait TranscriptionResultPublisher { fn publish_result(&self, conference: &JvbConferenceHandle, result: &TranscriptionResult); fn publish_translation(&self, conference: &JvbConferenceHandle, result: &TranslationResult); }`. Publishers get `Arc` handles; the fan-out in `TranscriptHandler` iterates them in registration order. Keep fact 3's drop-after-leave semantics at the XMPP layer, not here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Interface dispatch per result; message rate is per speech segment and translation, not per packet. Checklist (docs/10#5): 1-4. no allocation, lock, or syscall of its own. 5. at 10x, cost stays in implementers. 6. no technique applies.

## Tests and fixtures

No upstream test targets this interface; reuse fixture `sip/transcription-session/` from the `Transcriber` record. Port-level tests: both publish methods dispatch (fact 1), event-listener registration for capable publishers (fact 2).

## Open questions

none.
