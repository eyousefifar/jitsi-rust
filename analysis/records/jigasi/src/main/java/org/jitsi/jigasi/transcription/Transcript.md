---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/Transcript.java
lang: java
loc: 331
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [serde, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/transcript-json/", "sip/transcript-events/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java]]"
---
## Purpose

`Transcript` accumulates the whole session's transcript: start/end bookkeeping, four event lists, and the initial participant set. At the end, `getTranscript(publisher)` drives a formatter to produce the final artifact (text file or JSON).

## In the system

The `Transcriber` owns one instance and registers it as its first `TranscriptionListener` (jigasi:.../transcription/Transcriber.java:127, 214). Membership events reach it through `notifyJoined`/`notifyLeft`/`notifyRaisedHand` from the transcriber (jigasi:.../transcription/Transcriber.java:285-289, 455-459); speech reaches it through `notify` (jigasi:.../transcription/Transcriber.java:852-858). The session publishes it at stop: `promise.publish(transcriber.getTranscript())` (jigasi:.../TranscriptionGatewaySession.java:291-299).

## Behavior notes

1. Event taxonomy: `START, SPEECH, JOIN, LEAVE, RAISE_HAND, WILL_END, END` (jigasi:.../transcription/Transcript.java:35-44).
2. Storage is four `LinkedList`s (speech, joined, left, raised hand) plus the `started`/`ended` events and the initial participant list (jigasi:.../transcription/Transcript.java:49-80).
3. `notify(result)` stores only final (non-interim) results, and only after `started` (jigasi:.../transcription/Transcript.java:131-139). `completed` and `failed` are no-ops (jigasi:.../transcription/Transcript.java:142-151).
4. `started(roomName, roomUrl, participants)` is idempotent: the first call wins, later calls return null (jigasi:.../transcription/Transcript.java:185-201). A package-private overload without room fields exists (jigasi:.../transcription/Transcript.java:161-173).
5. `ended()` requires started and records once; `willEnd()` can fire repeatedly while not ended and is not stored (jigasi:.../transcription/Transcript.java:209-235).
6. `notifyJoined` is `synchronized` and dedups joins by participant equality; the comment names the duplicate source: `WaitForConferenceMemberThread` at conference start (jigasi:.../transcription/Transcript.java:244-264). `notifyLeft` and `notifyRaisedHand` are not synchronized (jigasi:.../transcription/Transcript.java:273-306).
7. All events are gated on `started != null && ended == null`; events outside the window are dropped (jigasi:.../transcription/Transcript.java:246, 275, 296).
8. `getTranscript(publisher)` feeds a fluent formatter in fixed order: start, initial participants, room, url, speech, raise-hand, join, leave, end (jigasi:.../transcription/Transcript.java:316-329).

## Rust design

`struct Transcript` owned by the transcriber actor: `window: EventWindow` (started: Option<Event>, ended: Option<Event>), `speech: Vec<SpeechRecord>`, `joins/leaves/raises: Vec<TranscriptEvent>`, `initial: Vec<ParticipantId>`, `room_name/room_url: String`. Because the actor serializes mutation, facts 6's lock and the unsynchronized lists disappear; `notifyJoined` dedup becomes a set of joined participant ids (fixing identity-equality reliance; upstream dedup works only because `Participant` lacks an `equals` override, so it is reference equality). Formatter port: keep the upstream feed order (fact 8) so JSON key order matches; `serde_json` with an ordered struct reproduces it (fixture `sip/transcript-json/` pins the object). Interim filtering (fact 3) stays explicit.

## Performance opportunities

| Idea | Expected gain | Expected risk | First-principles reason |
|---|---|---|---|
| Pre-size event vectors and store ids, not participant references | Removes repeated growth copies; events stay small | low | Checklist item 1 (docs/10#5): each event is one allocation either way, but LinkedList nodes are three allocations per event upstream; at 10x speakers x hours, the join-dedup linear scan over `joinedEvents` (fact 6) is the first cost that grows |

Checklist (docs/10#5): 1. three allocations per event upstream, one downstream. 2. no audio copies here. 3. the `synchronized notifyJoined` monitor collapses into the actor. 4. no syscalls; file writing lives in publishers. 5. at 10x: join dedup scan and list growth. 6. none of S1-S9 applies; this is a bounded-rate collector, not a packet path.

## Tests and fixtures

No upstream unit test exists for this class. Required: fixture `sip/transcript-json/` — one full `LocalJsonTranscriptHandler` transcript document (header keys, events array, participant objects) plus `sip/transcript-events/` for the raw event sequence. Port-level tests: idempotent started (fact 4), ended gating (fact 7), join dedup (fact 6), interim exclusion (fact 3), formatter feed order (fact 8).

## Open questions

1. `Participant.equals` is identity, so the join dedup compares references; two `Participant` objects for one identifier cannot coexist in the transcriber map, but confirm no second-construction path exists (jigasi:.../transcription/Transcriber.java:308-315 covers creation; `unverified` beyond it). blocked: not answerable from the corpus; needs port-time verification

## 