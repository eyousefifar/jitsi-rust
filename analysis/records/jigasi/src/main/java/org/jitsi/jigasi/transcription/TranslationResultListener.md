---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResultListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranslationResultListener.java
lang: java
loc: 30
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: ["json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
---

## Purpose

`TranslationResultListener` is the one-method callback interface for translated results: `notify(TranslationResult)`.

## In the system

`TranslationManager` holds the listener list and invokes it on a thread pool after translation (jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java:41-43, 180-200). `Transcriber.addTranslationListener` delegates registration to the manager (jigasi:.../transcription/Transcriber.java:634-642). `TranscriptionGatewaySession` implements the interface to push translations into the MUC room (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:52, 496-498).

## Behavior notes

1. Single method `void notify(TranslationResult result)`; no result or error channel exists (jigasi:.../transcription/TranslationResultListener.java:21-30).
2. Calls arrive from `TranslationManager`'s pool after the final-result gate, so a slow listener delays other listeners in the same fan-out loop (jigasi:.../transcription/TranslationManager.java:186-194).

## Rust design

Fold into the `Transcriber` actor design (see its record): the manager becomes a broadcast channel of `TranslationResult`; subscribers replace the interface. The session's room publish keeps its own task so one slow MUC send never blocks the fan-out (fixes fact 2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Interface only; the fan-out cost lives in TranslationManager and is covered there |

Checklist (docs/10#5): not on a data path; no allocations, locks, or syscalls of its own.

## Tests and fixtures

Reason tests_to_port is empty: the interface has no logic to test upstream. The channel-based replacement is exercised inside the `TranslationManager` port tests.

## Open questions

none
