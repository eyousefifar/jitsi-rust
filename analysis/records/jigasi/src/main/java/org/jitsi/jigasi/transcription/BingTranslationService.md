---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java
lang: java
loc: 241
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-004]
touchpoints: []
rust_crates: [reqwest, serde, tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["bing-translate/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationService.java]]"
---
## Purpose

`BingTranslationService` translates interim and final speech text through the Microsoft Translator Text API v3. It is one of three swappable `TranslationService` backends, chosen by the translation feature config.

## In the system

`TranslationManager` holds one service instance and calls `translate` once per `TranscriptionResult` per subscribed target language, skipping the speaker's own source language (jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java:131-163). The sibling implementations are `LibreTranslateTranslationService` and `GoogleCloudTranslationService` (jigasi:src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java). Results flow back as `TranslationResult` events to transcript listeners.

## Behavior notes

1. Config keys (BingTranslationService.java:61-87, 100-110): `org.jitsi.jigasi.transcription.bing.subscription_key` (empty default), `...bing.subscription_region`, `...bing.endpoint` (default `https://api.cognitive.microsofttranslator.com`), `...bing.api_version` (default `3.0`).
2. A missing subscription key makes every translation a logged error and an empty string, never a thrown error (BingTranslationService.java:140-145).
3. Language normalization strips regional suffix and case: `en-GB`, `en_GB`, `enGB` all become `en`; null becomes `auto`; regex `[-_A-Z].*` (BingTranslationService.java:123-131). This mirrors jitsi-meet's `_getPrimaryLanguageCode` and LibreTranslate (BingTranslationService.java:113-118).
4. Request shape: `POST {endpoint}/translate?api-version={v}&to={to}` with `from` omitted exactly when the normalized source is `auto` (BingTranslationService.java:150-162). Body is a JSON array `[{"Text": <sourceText>}]` with HTML escaping disabled (BingTranslationService.java:164-171).
5. Headers: `Accept` and `Content-type` `application/json`, `Ocp-Apim-Subscription-Key`, and `Ocp-Apim-Subscription-Region` only when the region is set (BingTranslationService.java:179-187).
6. Success requires HTTP 200 and a non-empty first `translations` entry; anything else logs and returns `""` (BingTranslationService.java:190-212). The response type is `[{"translations": [{"text", "to"}]}]` (BingTranslationService.java:227-240).
7. Each call builds a fresh HTTP client and runs synchronously on the caller's thread (BingTranslationService.java:174-175); the caller is the transcription result path, so one slow API call blocks that speech segment's fan-out.

## Rust design

A `TranslationService` trait (`async fn translate(&self, text: &str, from: &str, to: &str) -> String`) with this as the Azure backend: a `reqwest::Client` built once with the key and region as default headers, `serde` structs for the request array and `BingResponse`. Keep the exact URL assembly, header names, and empty-string-on-error semantics of facts 2-6; subscribers of `TranslationResult` treat empty text as no translation, so the port must not turn errors into skipped languages.

Language normalization ports as one function with the same `[-_A-Z].*` prefix-strip semantics (fact 3), shared with LibreTranslate via a common helper.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse one HTTP client with a connection pool | Removes TCP+TLS handshake per translation | low | Checklist item 4: upstream does a full client build plus handshake per call (fact 7); translations run per speech segment per language, so a busy room pays a handshake per segment |

Checklist (docs/10#5): 1-2. one small JSON body per call; fine. 3. no locks beyond the manager's language set. 4. one outbound HTTPS call per translation, irreducible without batching; batching would change API semantics, so pool instead. 5. at 10x: languages x segments multiplies calls; pooled connections keep it at one handshake per keep-alive window. 6. no packet-path technique applies.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`bing-translate/`): one recorded request/response pair (headers of fact 5, body of fact 4, response of fact 6) against a mock server. Port-level tests: language normalization table (fact 3), missing-key empty result (fact 2), `from` omission on auto (fact 4), non-200 and empty-translations empty results (fact 6).

## Open questions

1. Which config key selects Bing over LibreTranslate/Google for translation (`TranscriptionHandler`/session wiring) lives outside this file; confirm in the `TranslationManager` record before wiring the port's backend selection. blocked: needs live capture or deployment survey — not statically answerable

## 