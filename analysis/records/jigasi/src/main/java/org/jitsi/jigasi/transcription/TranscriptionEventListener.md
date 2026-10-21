---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java
lang: java
loc: 33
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
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
---

## Purpose

`TranscriptionEventListener` receives every `TranscriptEvent` a `Transcriber` creates: start, end, will-end, speech, join, leave, and raise hand. It is the lifecycle tap that drives transcription status signaling.

## In the system

`Transcriber.fireTranscribeEvent` walks its listener list for every event (Transcriber.java:899-909). `TranscriptionGatewaySession` implements the interface and maps `START` and `WILL_END` to the `transcription-status` presence extension, ON and OFF (TranscriptionGatewaySession.java:763-780). Registration happens for the session itself (TranscriptionGatewaySession.java:231), for transcription services that implement it (TranscriptionGatewaySession.java:157-161), and for result publishers that implement it (TranscriptionGatewaySession.java:222-228). `RemotePublisherTranscriptionHandler` is such a publisher (RemotePublisherTranscriptionHandler.java:31-32).

## Behavior notes

1. One callback: `notify(Transcriber transcriber, TranscriptEvent event)`, passing the source transcriber so the listener can query it (TranscriptionEventListener.java:25-33).
2. Events fire for all seven `TranscriptEventType` values; filtering is the listener's job, as the session filters to `START` and `WILL_END` (Transcriber.java:899-909; TranscriptionGatewaySession.java:763-780).
3. The listener list is a plain `ArrayList` mutated without synchronization, and callbacks run synchronously on the event-creating thread (Transcriber.java:149, 899-909).

## Rust design

`trait TranscriptionEventListener: Send` with `fn notify(&self, source: &TranscriberHandle, event: &TranscriptEvent)`, or an event `broadcast` channel per transcriber. The `Transcriber` actor sends every event on it; the session port subscribes and keeps the exact `START`/`WILL_END` to ON/OFF mapping, because that mapping is what makes stock clients show and hide the transcribing indicator (docs/04). Fact 3's unsynchronized list disappears into the actor.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Event rate is per membership change and per speech segment, not per packet. Checklist (docs/10#5): 1-4. one dispatch per listener per event; no locks or syscalls in the interface. 5. at 10x participants, join/leave events grow linearly and stay cheap. 6. no technique applies.

## Tests and fixtures

No upstream test targets this interface; fixture `sip/transcription-session/` from the `Transcriber` record drives the event sequence. Port-level tests: every event reaches every listener (facts 1-2), the session maps `WILL_END` to OFF even while still transcribing (TranscriptionGatewaySession.java:765-776).

## Open questions

none.
