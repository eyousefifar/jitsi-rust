---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java
lang: java
loc: 551
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-si-005]
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [serde_json, tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/json-transcript-messages/", "sip/json-final-transcript/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SpeechEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
---
## Purpose

`LocalJsonTranscriptHandler` renders transcription output as JSON. Live results and translations go to the MUC room as `json-message` bodies; the final transcript is saved as one JSON file per conference. The message and file schemas are the contract that jitsi-meet's subtitles UI and transcript download rely on.

## In the system

`TranscriptHandler` registers it for MUC results when `...SEND_JSON` is on and for file saving when `...SAVE_JSON` is on (TranscriptHandler.java:104-125). It extends `AbstractTranscriptPublisher<JSONObject>`, so it is both a `TranscriptionResultPublisher` and a `TranscriptPublisher` (LocalJsonTranscriptHandler.java:55-57; AbstractTranscriptPublisher.java:40-43). `RemotePublisherTranscriptionHandler` extends it and reuses `createTranscriptionJSONObject` (RemotePublisherTranscriptionHandler.java:31, 63-74). Live messages leave through `JvbConference.sendJsonMessage` (LocalJsonTranscriptHandler.java:229-237; JvbConference.java:2436-2466). Saved files are served by `TranscriptServerBundleActivator` from `AbstractTranscriptPublisher.getLogDirPath()` (rest/TranscriptServerBundleActivator.java:41-62).

## Behavior notes

1. The MUC result message is one flat "event" object with `type: "transcription-result"` added; it is built by `createTranscriptionJSONObject` from a `SpeechEvent` over the result (LocalJsonTranscriptHandler.java:228-258).
2. Schema constants fix the wire names (LocalJsonTranscriptHandler.java:64-220). Event object: `event`, `timestamp`, `participant`, `transcript`, `language`, `message_id`, `is_interim`, `stability`. Alternative object: `text`, `confidence`. Participant object: `name`, `id`, optional `email`, `avatar_url`, `identity_name`, `identity_id`, `identity_group_id`. Final transcript: `room_name`, `room_url`, `events`, `initial_participants`, `start_time`, `end_time`. MUC wrapper values: `transcription-result` and `translation-result`.
3. `addEventDescriptions` writes the event type as the enum name string (`START`, `SPEECH`, `JOIN`, `LEAVE`, `RAISE_HAND`, `WILL_END`, `END` from `Transcript.TranscriptEventType`, Transcript.java:35-44) and the timestamp as epoch milliseconds (LocalJsonTranscriptHandler.java:331-342).
4. `addAlternatives` writes the array of `{text, confidence}` plus `language`, `is_interim`, `message_id` (UUID string), and `stability` (LocalJsonTranscriptHandler.java:355-378).
5. The translation message reuses the event skeleton and adds `type: "translation-result"`, top-level `language`, top-level `text` (the `JSON_KEY_ALTERNATIVE_TEXT` constant), and `message_id` from the source result; it has no `transcript` array (LocalJsonTranscriptHandler.java:266-282).
6. Participant JSON always has `name` and `id`; the optional identity fields appear only when non-null (LocalJsonTranscriptHandler.java:388-426).
7. The final transcript omits `room_name`/`room_url` when empty and writes `start_time`/`end_time` as `Instant.toString()` ISO-8601 strings; events are the pre-formatted objects sorted earliest first (LocalJsonTranscriptHandler.java:441-515; AbstractTranscriptPublisher.java:600-613).
8. `JSONPublishPromise` names the file `transcript_<instant>_<uuid>.json` and writes it into `<logdir>/<random-uuid-dir>/`; the directory and file names come from `generateHardToGuessTimeString` (LocalJsonTranscriptHandler.java:517-550; AbstractTranscriptPublisher.java:162-175, 185-216).
9. The saved transcript is produced by `Transcript.getTranscript(this)`, which replays the stored events through a fresh formatter in insertion order per category (Transcript.java:316-335).
10. `JvbConference.sendJsonMessage` enqueues the JSON on the XMPP send queue and drops it with a log when the room is null or already left (JvbConference.java:2436-2466).

## Rust design

Typed `serde` structs mirror facts 2-6 exactly: `EventJson`, `AlternativeJson`, `ParticipantJson`, `FinalTranscriptJson`, with `#[serde(rename)]` for every key. Event type is an enum serialized as the seven upstream names (fact 3). Timestamps: `u64` epoch millis in event objects, RFC 3339 strings in the final transcript (fact 7). Interim results keep `message_id`, so the client update path stays intact; this is the wire-compat core of the record.

The two roles split: a `TranscriptionResultPublisher` impl serializes and hands the string to the conference handle (which owns the send queue, fact 10), and a `TranscriptPublisher` impl renders `FinalTranscriptJson` from the transcript store (fact 9) and writes one file via `tokio::fs` with the fact 8 naming scheme. `RemotePublisherTranscriptionHandler` keeps extending this publisher.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Checklist (docs/10#5): 1. one JSON tree per message; the message rate is per speech segment and per interim update, not per packet. 2. one serialization copy per message; irreducible without changing the wire format. 3. no locks. 4. one XMPP send per message; the file write happens once per conference. 5. at 10x participants, interim updates multiply; the bounded win would be batching interims, which changes visible update timing, so the port keeps per-message sends. 6. no packet-path technique applies.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixtures (risk gate for `risk: high`, because this is client-visible wire material): `sip/json-transcript-messages/` — golden JSON bodies for a speech message with two alternatives, an interim update with the same `message_id`, and a translation message (facts 1-6); `sip/json-final-transcript/` — one golden final transcript with empty room URL and unsorted input events (facts 7-9). Port-level tests: key names and types against the goldens, optional-field omission (fact 6), event sort order (fact 7), once-only publish (AbstractTranscriptPublisher.java:706-725).

## Open questions

1. The exact consumer of these messages is jitsi-meet's subtitles feature; the parsing side is `unverified` here. Confirm the tolerated field set when the client-behavior records are written. blocked: not answerable from the corpus; needs port-time verification
2. `org.json.simple` object ordering in the saved file is unspecified upstream; decide whether the Rust port guarantees insertion order and encode the choice in the `sip/json-final-transcript/` golden. blocked: port design decision (record the choice at implementation time)

## 