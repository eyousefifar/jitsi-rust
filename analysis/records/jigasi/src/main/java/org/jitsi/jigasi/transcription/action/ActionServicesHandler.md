---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java
lang: java
loc: 260
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-006]
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, reqwest, serde_json, regex, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/action-handler/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java]]"
---
## Purpose

`ActionServicesHandler` is the voice-command webhook. It loads phrase/URL pairs from config at startup, matches final transcription text against the phrases case-insensitively, strips everything through the phrase, and POSTs the remainder as JSON to the action's URL. At conference end it POSTs an END event to every URL the conference touched.

## In the system

`TranscriptionGateway` initializes the singleton at bundle start and calls `stop()` at shutdown (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java:128, 137). `Transcriber.willStop`/`stop` call `notifyActionServices(transcriber, event)` (jigasi:.../transcription/Transcriber.java:530-531, 564-565). `GoogleCloudTranscriptionService` feeds it every final result (jigasi:.../transcription/GoogleCloudTranscriptionService.java:1066-1067) and reads `getPhrases` to bias its recognizer with the configured phrases (jigasi:.../transcription/GoogleCloudTranscriptionService.java:395).

## Behavior notes

1. Config shape: every property under prefix `org.jitsi.jigasi.transcription.action` named `<action_name>.PHRASE` or `<action_name>.URL`; action names are collected from the property suffixes (jigasi:.../action/ActionServicesHandler.java:56-67, 100-109).
2. Each phrase compiles to a `Pattern.quote`d, case-insensitive regex keyed to its handler; matching is `find` (anywhere in the text, not anchored) (jigasi:.../action/ActionServicesHandler.java:120-122, 176-177).
3. On a match, the payload is the transcription JSON from `LocalJsonTranscriptHandler.createTranscriptionJSONObject` for a rebuilt result whose text is everything after the match end, trimmed, plus `roomname` (jigasi:.../action/ActionServicesHandler.java:180-197; JSON keys at LocalJsonTranscriptHandler.java:64, 246).
4. Only the first alternative of a result is examined (jigasi:.../action/ActionServicesHandler.java:173-175).
5. `actionSources` records which handlers each room has triggered; the END path sends `{"roomname", "event": "END", "timestamp": epoch-milli}` to exactly those handlers and forgets the room (jigasi:.../action/ActionServicesHandler.java:207-221, 239-258; key names at LocalJsonTranscriptHandler.java:107, 112).
6. The event variant ignores everything except `TranscriptEventType.END`, so `Transcriber.willStop`'s WILL_END call is a no-op (jigasi:.../action/ActionServicesHandler.java:241-243; event minting at Transcriber.java:528, 562).
7. Both POSTs run synchronously on the caller's thread through `Util.postJSON` (jigasi:.../action/ActionServicesHandler.java:224, 257; Util behavior in its record). For the Google path the caller is the recognizer callback thread; for END it is the `Transcriber` stop path.
8. All mutable state is plain `HashMap`/`ArrayList` with no synchronization, while notification threads come from websocket callbacks and the transcriber executor; concurrent finals from two participants can corrupt `actionSources` (jigasi:.../action/ActionServicesHandler.java:77-88, 208-221).
9. `getInstance` returns null before `init`; callers that notify before gateway init would NPE (jigasi:.../action/ActionServicesHandler.java:130-143).
10. `stop()` does nothing; configured actions and the room map live for the process lifetime (jigasi:.../action/ActionServicesHandler.java:148-151).

## Rust design

One `ActionServicesHandler` struct in `crates/sip/src/transcription/action.rs`, built once at gateway startup and passed by `Arc` (no global). Fields: `Vec<(ActionHandler, Regex)>` (regex folded into the entry, replacing the side map of fact 2) and `Mutex<HashMap<RoomId, HashSet<HandlerId>>>` for fact 5. `notify(result)` runs the case-insensitive `find`, rebuilds the payload with text after the match, and hands each POST to `tokio::spawn` on the shared pooled client from the `Util` port — this removes fact 7's synchronous webhook from the recognizer callback while keeping payload bytes identical (the JSON body is the parity contract; fixture pins it). The END event of facts 5-6 ports as an enum `ActionEvent::End { room }` with the same epoch-milli timestamp and key names. Fix fact 9 by construction: the gateway constructs the handler before any session can exist. `getPhrases` stays a read over the handler list for the Google speech-context feature (fact: GoogleCloudTranscriptionService.java:395).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Regex set instead of one `find` per action | One pass over the text regardless of action count | low | Checklist item 1/5: `notifyActionServices` re-extracts the alternative and re-matches per action (fact 2); `regex::RegexSet` makes it one scan for N actions |

Checklist (docs/10#5): 1. one JSON build per matched action, unchanged. 2. one string copy for the stripped text, unchanged. 3. no locks on the match path upstream; the port's room map is only touched on match, not per frame. 4. POSTs are the syscall cost; moved off-thread per the design, count unchanged. 5. at 10x actions, the per-action scan dominates; the set fixes it. 6. no S1-S9 applies.

## Tests and fixtures

No upstream unit test. Required before the port passes: fixture `sip/action-handler/` — golden JSON bodies: one match payload (fact 3, with stripped text and `roomname`), one END payload (fact 5), captured from a stock jigasi with a two-action config. Port-level tests: case-insensitive mid-sentence match (fact 2), no match = no POST, END only after a prior match for that room (facts 5-6), null-safety behavior at startup (fact 9, port returns an error instead).

## Open questions

1. `getPropertyNamesByPrefix` ordering is undefined, so with two actions matching the same text the POST order is nondeterministic upstream (fact 2 iterates a `HashMap`); confirm whether any consumer cares before freezing fixture ordering. blocked: not answerable from the corpus; needs port-time verification
2. Whether interim results can trigger actions: the Google service calls `notifyActionServices` for results that pass its final-filter (jigasi:.../transcription/GoogleCloudTranscriptionService.java:1055-1068); verify the gate and pin it in the fixture. blocked: not answerable from the corpus; needs port-time verification

## 