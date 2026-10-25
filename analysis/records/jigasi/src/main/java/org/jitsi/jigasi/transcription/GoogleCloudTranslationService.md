---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java
lang: java
loc: 65
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: adapt
risk: low
requirements: [R-si-004]
touchpoints: []
rust_crates: [reqwest, serde, tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["google-translate/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationService.java]]"
---
## Purpose

`GoogleCloudTranslationService` translates text through the Google Cloud Translation API. It is the default `TranslationService` backend and one of three swappable implementations.

## In the system

`Transcriber.configureTranslationManager` instantiates it as the fallback when no custom translation service class is configured (Transcriber.java:267-270). The created instance goes into `TranslationManager`, which calls `translate` once per final result per subscribed target language (TranslationManager.java:157-160); the interface it implements is `TranslationService` (TranslationService.java:26-38). Sibling backends: `LibreTranslateTranslationService`, `BingTranslationService`.

## Behavior notes

1. One process-wide client: the `Translate` instance is a `static final` built from `TranslateOptions.getDefaultInstance()`, so the Google SDK pools connections across calls (GoogleCloudTranslationService.java:47-48).
2. Credentials come from the environment, not from jigasi config; the class comment requires the Google Cloud SDK setup on the host machine (GoogleCloudTranslationService.java:23-31). The exact credential lookup is SDK-internal and `unverified`.
3. The translation model is pinned to `nmt` (neural machine translation) via a static `TranslateOption.model("nmt")` (GoogleCloudTranslationService.java:42).
4. `translate` passes the source and target language strings straight into `TranslateOption.sourceLanguage`/`targetLanguage`. There is no language normalization and no null check, unlike the other two backends (GoogleCloudTranslationService.java:54-64).
5. There is no error handling: SDK failures propagate as runtime exceptions to the caller, instead of returning an empty string like `LibreTranslateTranslationService` and `BingTranslationService` do (GoogleCloudTranslationService.java:54-64).

## Rust design

`decision: adapt` because the Google Cloud Translate Java SDK has no Rust equivalent. Keep the observable behavior: one shared client, the `model=nmt` parameter, and the raw language strings of fact 4. Port it as the Google backend of the `TranslationService` trait (`async fn translate(&self, text: &str, from: &str, to: &str) -> Result<String, Error>`): a `reqwest::Client` built once, calling the Google Translation REST endpoint with `model=nmt`, `source`, `target`, `q`; authentication uses an Application Default Credentials token flow (fact 2).

Two deliberate changes, both safe: fact 5's exception propagation becomes an `Err` value, and the `TranslationManager` port logs it and skips the language instead of losing the whole fan-out (Java loses the whole task anyway when the runnable throws); and no wire surface changes, since translations reach clients only through the `translation-result` MUC JSON message.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Upstream already shares one client for the process (fact 1), so pooling exists. The call rate is per final speech segment per language, not per packet; checklist (docs/10#5) items 1-4 are one small HTTP request per call, item 5 breaks in `TranslationManager` fan-out, not here, and item 6 has no packet-path technique.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`google-translate/`): one recorded request/response pair pinning the `model=nmt`, `source`, `target`, `q` parameters, so the REST port matches what the Java SDK sends. Port-level tests: parameter mapping (facts 3-4), error path returns `Err` and the manager skips the language (fact 5).

## Open questions

1. Which Google API version the Java SDK currently targets (v2 vs v3beta) decides the exact REST path of the fixture. Resolve by capturing one real request from a stock jigasi run. blocked: capturing one real request from a stock jigasi run — not answerable statically in this pass

## 