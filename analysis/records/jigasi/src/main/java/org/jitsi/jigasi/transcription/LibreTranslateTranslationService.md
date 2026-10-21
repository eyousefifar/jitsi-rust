---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/LibreTranslateTranslationService.java
lang: java
loc: 140
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [reqwest, serde, tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["libre-translate/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/BingTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationService.java]]"
---

## Purpose

`LibreTranslateTranslationService` translates text through a self-hosted LibreTranslate instance. It is one of three swappable `TranslationService` backends.

## In the system

`TranslationManager` holds one service instance and calls `translate` per final `TranscriptionResult` per subscribed target language (TranslationManager.java:149-166). The service is selected by class name in `Transcriber.configureTranslationManager` when the custom-class config names it (Transcriber.java:247-256). The interface is `TranslationService` (TranslationService.java:26-38).

## Behavior notes

1. Config key `org.jitsi.jigasi.transcription.libreTranslate.api_url` with default `http://libretranslate:5000/translate`, read once in the constructor (LibreTranslateTranslationService.java:63-74).
2. `getPrimaryLanguageCode` maps null to `auto` and strips the regional suffix and uppercase letters with the regex `[-_A-Z].*`; `en-GB`, `en_GB`, `enGB` all become `en` (LibreTranslateTranslationService.java:86-95). The comment says it mirrors jitsi-meet's `_getPrimaryLanguageCode` (LibreTranslateTranslationService.java:76-85).
3. Request body is one JSON object with `q`, `source`, `target`, `format: "text"`, and a hardcoded empty `api_key`, serialized with HTML escaping disabled; headers are `Accept` and `Content-type: application/json`; the method is POST to the configured URL (LibreTranslateTranslationService.java:101-120). The empty `api_key` means only unauthenticated instances work.
4. A non-200 response logs and returns `""` (LibreTranslateTranslationService.java:123-128). An `IOException` logs and returns `""` (LibreTranslateTranslationService.java:133-138).
5. A 200 response is parsed into `LibreTranslateResponse.translatedText` with Gson and returned; a body without that field returns null (LibreTranslateTranslationService.java:50-58, 129-131). What downstream does with null text is `unverified`.
6. Each call builds a fresh HTTP client and runs synchronously on the caller thread (LibreTranslateTranslationService.java:114-120); the caller is the translation worker of `TranslationManager`, so one slow call blocks that worker's next result.

## Rust design

The Google backend pattern applies here directly: one reused `reqwest::Client`, `serde` structs for the payload of fact 3 and the response of fact 5. Keep the exact URL assembly, header names, `format: "text"`, and the empty-string-on-error semantics of facts 3-4, because `TranslationResult` consumers treat empty text as no translation.

Share the language normalization of fact 2 as one helper with `BingTranslationService`, whose record already specifies the same `[-_A-Z].*` rule (BingTranslationService.java:123-131). Fix fact 5's null path: a 200 response without `translatedText` returns `Err`, and the manager logs it like other errors.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse one HTTP client with a connection pool | Removes a TCP handshake per translation | low | Checklist item 4: upstream builds a client and connection per call (fact 6); translations run per final segment per language, so a busy room pays a handshake per segment |

Checklist (docs/10#5): 1-2. one small JSON body and parse per call; fine. 3. no locks here. 4. one outbound HTTP call per translation; batching would change API semantics, so pool instead. 5. at 10x, languages times segments multiplies calls; pooled keep-alive keeps it at one handshake per window. 6. no packet-path technique applies.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`libre-translate/`): one recorded request/response pair pinning the body of fact 3 and a non-200 case for fact 4, against a mock server. Port-level tests: normalization table of fact 2, empty result on non-200 and IO error (fact 4), missing `translatedText` field (fact 5).

## Open questions

none.
