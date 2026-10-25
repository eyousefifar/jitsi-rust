---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java
lang: java
loc: 164
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcript-events/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java]]"
---
## Purpose

`TranscriptEvent` is a timestamped transcript event: conference start, end, will-end, or a named participant's join, leave, or raise-hand. `SpeechEvent` subclasses it to carry a `TranscriptionResult`.

## In the system

Only `Transcript` constructs events, with `Instant.now()` at creation (jigasi:.../transcription/Transcript.java:166, 194, 214, 231, 257, 277, 298). The `Transcriber` fires each returned event to its `TranscriptionEventListener`s (jigasi:.../transcription/Transcriber.java:904-910). Consumers: `TranscriptionGatewaySession.notify` maps START/WILL_END to `TranscriptionStatusExtension` ON/OFF presence (jigasi:.../TranscriptionGatewaySession.java:755-776); `LocalJsonTranscriptHandler.addEventDescriptions` serializes join/leave to JSON with `event` and `timestamp` keys (jigasi:.../transcription/LocalJsonTranscriptHandler.java:334-341).

## Behavior notes

1. Two constructors: one with a participant (any type), one without that accepts only START, WILL_END, END and throws `IllegalArgumentException` otherwise (jigasi:.../transcription/TranscriptEvent.java:55-87).
2. `participant` is null for START/WILL_END/END; `getName` and `getID` dereference it without a null check and throw `NullPointerException` for those types (jigasi:.../transcription/TranscriptEvent.java:104-117).
3. Ordering is by `Instant` only; `compareTo` delegates to the timestamp (jigasi:.../transcription/TranscriptEvent.java:140-144).
4. `equals` compares timestamps only; two events at the same instant are equal regardless of type or participant, and `hashCode` is not overridden (jigasi:.../transcription/TranscriptEvent.java:150-154). This equality is what `BaseFormatter.formattedEvents` (a `HashMap`) keys on, so same-instant events collide (jigasi:.../transcription/AbstractTranscriptPublisher.java:429).
5. `getParticipant()` exposes the raw `Participant` (jigasi:.../transcription/TranscriptEvent.java:160-163).

## Rust design

`enum TranscriptEventKind { Start, WillEnd, End, Join, Leave, RaiseHand }` and `struct TranscriptEvent { kind, at: SystemTime, participant: Option<ParticipantId> }`. Enforce the constructor rule (fact 1) with a constructor that pairs kind and participant: start/will_end/end carry `None`, the rest carry `Some`. Store `participant: Option<ParticipantId>` (an id plus a resolved display name), never an object handle, so events outlive participants. Keep timestamp-ordered sorting for transcript rendering, but key formatter maps by a monotonic event index, fixing fact 4's collision; safe because the upstream ordering intent is the sort in `getSortedEvents` (jigasi:.../transcription/AbstractTranscriptPublisher.java:600-604). JSON serialization keys (`event`, `timestamp` epoch millis) must match `LocalJsonTranscriptHandler` exactly.

## Performance opportunities

None applies. Events are created once per membership change or speech result, not per packet (checklist docs/10#5 item 1: one small allocation per event; at 10x speakers this is noise).

## Tests and fixtures

No upstream unit test exists for this class. Fixture `sip/transcript-events/` (part of `sip/transcription-session/`): the event sequence start -> joins -> speech -> will-end -> end with timestamps, feeding both the JSON publisher and the status-extension mapping. Port-level tests: constructor validation, sort order, JSON shape.

## Open questions

1. Whether any remote-publisher consumer relies on same-instant event collapse (fact 4); resolve against a captured `RemotePublisherTranscriptionHandler` POST body before changing the keying. blocked: needs live capture or deployment survey — not statically answerable

## 