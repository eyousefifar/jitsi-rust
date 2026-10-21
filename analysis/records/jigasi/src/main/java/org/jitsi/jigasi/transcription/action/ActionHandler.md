---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionHandler.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/action/ActionHandler.java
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
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
---

## Purpose

`ActionHandler` is a value object for one voice command: a name (logging only), a phrase to detect, and the URL to POST the detected result to.

## In the system

`ActionServicesHandler` constructs one per configured action name from two config properties and indexes it by a case-insensitive compiled pattern of its phrase (jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java:111-123). The handler object then only supplies `getPhrase`, `getUrl`, `getName` to that logic and to `GoogleCloudTranscriptionService`'s speech-context bootstrap (jigasi:.../transcription/GoogleCloudTranscriptionService.java:395).

## Behavior notes

1. Three fields set once in the constructor, only getters exist; the class has no behavior (jigasi:.../action/ActionHandler.java:49-81).
2. `phrase` feeds a `Pattern.quote`d, case-insensitive regex; `url` is the POST target; `name` is log-only (jigasi:.../action/ActionServicesHandler.java:113-122, 200-205).
3. A null phrase would make `Pattern.compile(null)` throw at construction; upstream does no validation (jigasi:.../action/ActionServicesHandler.java:120-122, constructor at ActionHandler.java:49-54).

## Rust design

`struct ActionHandler { name: String, phrase: String, url: Url }` in `crates/sip/src/transcription/action.rs`, with the compiled `Regex` built once alongside it (the port pairs `handler + regex` instead of the upstream side map). Validate `phrase` non-empty and `url` parseable at load; upstream fact 3's crash-at-construction becomes a config-load error, which is safer and still observable.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Value object; per-message cost lives in the pattern matching of ActionServicesHandler |

Checklist (docs/10#5): not on a data path; no allocations, locks, or syscalls of its own.

## Tests and fixtures

Nothing to port. Covered by the ActionServicesHandler port tests (config parsing produces handlers with the expected phrase/url/name).

## Open questions

none
