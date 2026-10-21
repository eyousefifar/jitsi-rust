---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java
lang: java
loc: 92
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResultListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
---

## Purpose

`TranslationResult` is the value object for one translated speech segment. It bundles the target language tag, the translated text, and the `TranscriptionResult` it came from.

## In the system

`TranslationManager.getTranslations` constructs one per target language per final result (jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java:132-166). `notify` fans them out to `TranslationResultListener`s (jigasi:.../transcription/TranslationManager.java:180-200). `TranscriptionGatewaySession` receives them and publishes to the room (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:496-498, 743-746); `TranscriptHandler.publishTranslationResult` forwards each to the registered publishers (jigasi:.../transcription/TranscriptHandler.java:157-164).

## Behavior notes

1. Three immutable-by-convention fields set once in the constructor: `language`, `text`, `transcriptionResult`; only getters exist (jigasi:.../transcription/TranslationResult.java:26-91).
2. The `language` field holds the target language tag; the translated `text` may be the empty string when the translation backend failed (jigasi:.../transcription/TranslationResult.java:53-60; empty-string semantics at jigasi:.../transcription/BingTranslationService.java:140-145).
3. It carries a back-reference to the source `TranscriptionResult`, so a listener can recover the participant, timestamps, and interim flag (jigasi:.../transcription/TranslationResult.java:40-43, 82-91).

## Rust design

A plain `struct TranslationResult { language: String, text: String, transcription_result: Arc<TranscriptionResult> }` in `crates/sip/src/transcription`. The back-reference becomes an `Arc` so the fan-out of fact 2 clones cheaply. Only translations of final results exist upstream (`!result.isInterim()` gate at jigasi:.../transcription/TranslationManager.java:184), so no interim variant is needed.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Value object built once per final result per language; construction cost is trivial and off any media path |

Checklist (docs/10#5): not on a data path; one allocation per translated segment on a thread-pool worker (fact: TranslationManager.java:186-194). 1-6 all trivial at this size.

## Tests and fixtures

Nothing to port; the class has no logic beyond getters. Covered indirectly by the `TranslationManager` port tests (fan-out count equals target-language set minus the speaker's own source language).

## Open questions

none
