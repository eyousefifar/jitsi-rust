---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/RemotePublisherTranscriptionHandler.java
lang: java
loc: 110
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-pr-001]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, reqwest, serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/remote-publisher-json/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResultPublisher.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java]]"
---
## Purpose

`RemotePublisherTranscriptionHandler` pushes transcription events and final results as JSON over HTTP POST to a configured list of remote services. It is the outbound webhook face of the transcription engine.

## In the system

It extends `LocalJsonTranscriptHandler` (reusing its JSON key set and `createTranscriptionJSONObject`) and implements `TranscriptionEventListener` (jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:30-33). The gateway session registers it as an event listener when it appears among the handler's publishers (jigasi:.../TranscriptionGatewaySession.java:223-231). Payload keys come from `LocalJsonTranscriptHandler.JSON_KEY_*` (jigasi:.../transcription/LocalJsonTranscriptHandler.java:64-206).

## Behavior notes

1. Constructor splits the comma-separated url string and trims each entry (jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:45-55).
2. `publish(jvbConference, result)` drops interim results, builds the transcription JSON object, adds `roomname` (`JSON_KEY_FINAL_TRANSCRIPT_ROOM_NAME`) and `event: "SPEECH"`, then POSTs to every url (jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:57-81).
3. `notify(transcriber, event)` sends: for JOIN/LEAVE, the event-description object from the parent (`addEventDescriptions`); for START/END, an object with `event` and epoch-milli `timestamp` (jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:83-109, jigasi:.../transcription/LocalJsonTranscriptHandler.java:334-341).
4. Delivery is synchronous and best-effort: `Util.postJSON` opens an `HttpURLConnection`, writes the body, and only logs on non-200 or failure; no retry, no queue (jigasi:.../transcription/Util.java:45-60, unverified tail beyond line 60).
5. Because `fireTranscribeEvent` runs on the caller's thread, each POST blocks that thread per url per event (jigasi:.../transcription/Transcriber.java:904-910, jigasi:.../transcription/RemotePublisherTranscriptionHandler.java:77-80, 105-108).

## Rust design

`struct RemotePublisher { urls: Vec<Url>, client: reqwest::Client }` in `crates/sip/src/transcription/publish.rs`. Send from a dedicated task fed by an `mpsc` channel of `PublisherMsg { Speech(json), Event(json) }`; the transcriber actor enqueues without awaiting. Payload parity is the contract: reuse the exact key names of `LocalJsonTranscriptHandler` (fact 2-3) pinned by fixture `sip/remote-publisher-json/`. Failures log and continue to the next url (fact 4 semantics); a bounded channel gives backpressure instead of unbounded listener-thread blocking (fixing fact 5). No retry is a documented behavior choice matching upstream.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Async client on a sender task with a bounded channel | Removes per-event blocking HTTP from the transcriber/session threads; keeps tail latency flat | low | Checklist item 3 (docs/10#5): upstream each POST blocks the event-firing thread per url (fact 5); a slow webhook stalls transcript delivery to the room |

Checklist (docs/10#5): 1. one JSON object per event, same as upstream. 2. one serialization. 3. the blocking POST moves off the callback thread — the main win. 4. syscalls are the HTTP posts themselves; batching across urls is not possible (distinct endpoints). 5. at 10x: N urls x event rate multiplies connections; keep one pooled `reqwest::Client`. 6. none of S1-S9 applies.

## Tests and fixtures

No upstream unit test exists. Required: fixture `sip/remote-publisher-json/` — captured POST bodies for a final result (with `roomname` + `event: SPEECH`), a JOIN, a LEAVE, a START, and an END. Port-level tests: interim drop (fact 2), url splitting and trimming (fact 1), key names byte-equal to upstream (facts 2-3), best-effort continue on one failing url (fact 4).

## Open questions

1. The exact error handling tail of `Util.postJSON` (timeouts, exception types) is `unverified` beyond jigasi:.../Util.java:60; read the full method before fixing the port's failure semantics. blocked: not answerable from the corpus; needs port-time verification
2. Whether publishers may also arrive through `TranscriptionGateway` configuration (handler wiring at jigasi:.../TranscriptionGateway.java:84) with this class selected; resolve in the `TranscriptionGateway` record. blocked: not answerable from the corpus; needs port-time verification

## 