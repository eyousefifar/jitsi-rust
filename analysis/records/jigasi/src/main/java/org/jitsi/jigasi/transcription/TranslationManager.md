---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java
lang: java
loc: 210
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-004]
touchpoints: ["translation-language@jabber:client"]
rust_crates: [tokio, reqwest, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/translation-fanout/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResultListener.java]]"
---
## Purpose

`TranslationManager` subscribes to transcription results and translates each final result into every requested target language. It owns the reference-counted target-language set and the translation listener fan-out.

## In the system

`Transcriber` creates it in `configureTranslationManager` and registers it as a transcription listener (Transcriber.java:214-222, 243-270). `Transcriber.updateParticipant` calls `addLanguage`/`removeLanguage` when a participant changes its `translation-language` presence, and `removeLanguage` when a participant leaves (Transcriber.java:417-435, 452). `TranscriptionGatewaySession.updateTranslateLanguages` adds and removes the conference-level additional languages through `transcriber.getTranslationManager()` (TranscriptionGatewaySession.java:803-820). `Transcriber.addTranslationListener` forwards into `addListener` (Transcriber.java:637-643); `TranscriptionGatewaySession` is such a listener and sends each `TranslationResult` to the room (TranscriptionGatewaySession.java:490-498, 741-745).

## Behavior notes

1. The class implements `TranscriptionListener`; the constructor takes the `TranslationService` (TranslationManager.java:30-65).
2. `languages` maps a target-language tag to the count of subscribers. `addLanguage` ignores null and empty strings and increments the count; `removeLanguage` decrements and removes at count 1 (TranslationManager.java:88-123).
3. Bug: `removeLanguage` reads `int count = languages.get(language)` with auto-unboxing; an absent language throws `NullPointerException`, for example after `completed()` cleared the map (TranslationManager.java:110-117).
4. Translation runs on one process-wide pool built by `Util.createNewThreadPool("jigasi-translation")`: 1 to 1000 threads on a `SynchronousQueue` with 60 s idle timeout (TranslationManager.java:54; Util.java:249-257).
5. `notify(result)` skips interim results and translates final results only (TranslationManager.java:179-197).
6. `getTranslations` snapshots the language keyset under the `languages` monitor, but stores the live `keySet()` view, not a copy; iterating it after the synchronized block can throw `ConcurrentModificationException` when another thread mutates the map (TranslationManager.java:139-149).
7. Per target language it skips the speaker's own source language and translates only the first alternative's text through the service (TranslationManager.java:149-166). A result without alternatives produces no translations (TranslationManager.java:147).
8. Fan-out copies the listener list under the `listeners` monitor and notifies each listener with every `TranslationResult` (TranslationManager.java:187-195). `addListener` rejects duplicates (TranslationManager.java:73-80).
9. `completed()` clears the language map; `failed(reason)` delegates to `completed()` (TranslationManager.java:199-209). The manager keeps its listeners after completion.

## Rust design

One `TranslationManager` task per `Transcriber` (docs/07 runtime model). It owns `languages: HashMap<String, u32>` and the listener set; the `TranscriptionResult` messages arrive on one `mpsc` channel, which removes both monitors of facts 2 and 8. `notify` becomes: if `result.is_interim`, return; else take a copied, sorted keyset (fact 6 fixed), filter out the speaker's source language (fact 7), and issue all translations concurrently with `futures::future::join_all` over the async `TranslationService` trait. Broadcast each `TranslationResult` to listeners on a broadcast channel. `removeLanguage` uses a checked `entry` (fact 3 fixed); `Stop` clears the map like fact 9.

The service backends live behind the trait of `GoogleCloudTranslationService` and `LibreTranslateTranslationService`; the selection mirrors `Transcriber.configureTranslationManager` (config-named backend, Google fallback). A per-language failure logs and continues, so one broken backend cannot drop the remaining languages.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Translate all target languages concurrently (`join_all`) | Last-translation latency drops from the sum of N calls to the slowest one | low | Checklist item 5: upstream runs N blocking HTTP calls serially on one pool thread per final result (facts 4, 7); with 5 languages the room sees a multiplied delay per spoken sentence |
| Replace the 1..1000-thread `SynchronousQueue` pool with the manager task | One task, no unbounded thread growth under a burst of results | low | Checklist item 5: fact 4's pool can spawn up to 1000 threads under load; the actor model caps concurrency explicitly |

Checklist (docs/10#5): 1. per result: one `TranslationResult` per language plus listener callbacks; unchanged. 2. one string per translation; irreducible. 3. two monitors removed by the actor. 4. one HTTP call per language per result; batching would change semantics. 5. at 10x, the serial fan-out and thread-pool growth break first; both are in the table. 6. no packet-path technique applies.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`sip/translation-fanout/`): one final result with two alternatives and target languages `en`, `de`, where one equals the speaker's source language, driving a mock service that records calls. Port-level tests: interim results skipped (fact 5), source-language skip and first-alternative-only input (fact 7), count-based add/remove including the absent-language case of fact 3, `completed` clears languages (fact 9), duplicate listener rejected (fact 8).

## Open questions

1. The custom-service config key `CUSTOM_TRANSLATION_SERVICE_PROP` lives in `Transcriber`; its exact property string is recorded there. Confirm during the `Transcriber` review pass. blocked: needs live capture or deployment survey — not statically answerable

## 