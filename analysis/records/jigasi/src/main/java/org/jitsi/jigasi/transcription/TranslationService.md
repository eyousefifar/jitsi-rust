---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranslationService.java
lang: java
loc: 38
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: []
rust_crates: [reqwest, tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java]]"
---

## Purpose

`TranslationService` is the one-method backend interface for text translation: `translate(sourceText, sourceLang, targetLang)` returning the translated string.

## In the system

`Transcriber` instantiates the configured implementation by reflection, falling back to `GoogleCloudTranslationService` (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:243-270). `TranslationManager` holds one instance and calls `translate` once per final result per subscribed target language, skipping the speaker's own source language (jigasi:.../transcription/TranslationManager.java:49, 131-166). Implementations: `BingTranslationService` (record exists), `LibreTranslateTranslationService`, `GoogleCloudTranslationService`.

## Behavior notes

1. Synchronous signature: `String translate(String, String, String)`; it blocks the caller, which is `TranslationManager`'s pool worker (jigasi:.../transcription/TranslationService.java:37; call site TranslationManager.java:152-156).
2. Contract is by convention only: backends return `""` on failure rather than throwing, and consumers treat empty text as no translation (jigasi:.../transcription/BingTranslationService.java:140-145, 190-212).
3. The `sourceLang` may be the literal `"auto"` path: `TranslationManager` passes the participant's source language, which can be null, and backends normalize null to `auto` (jigasi:.../transcription/TranslationManager.java:149-156; BingTranslationService.java:123-131).

## Rust design

One `trait TranslationService` in `crates/sip/src/transcription`: `async fn translate(&self, text: &str, source: Option<&str>, target: &str) -> TranslationOutcome`, where `TranslationOutcome` distinguishes `Text(String)` from `Failed` — this formalizes fact 2's silent empty string. The Bing backend exists as the record's model; Google and LibreTranslate follow the same trait. The reflection dispatch of fact 1 collapses into a config enum (pattern already stated in the `TranscriptionGateway` record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Interface only; per-backend costs (fresh HTTP clients, blocking calls) are covered in each implementation record |

Checklist (docs/10#5): not on a data path; no behavior of its own.

## Tests and fixtures

Nothing to port. Backend tests belong to each implementation record; add a trait-level test that `Failed` never reaches the MUC room as visible text.

## Open questions

none
