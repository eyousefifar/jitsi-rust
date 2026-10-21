---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java
lang: java
loc: 79
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [serde]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/json-transcript-messages/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
---

## Purpose

`TranscriptionAlternative` is one candidate transcription of a piece of audio: the recognized text plus a confidence value. A `TranscriptionResult` holds a list of these.

## In the system

`GoogleCloudTranscriptionService` wraps each API-provided alternative in this class (GoogleCloudTranscriptionService.java:353-355, 1011-1013). `LocalJsonTranscriptHandler` serializes text and confidence into the MUC message (LocalJsonTranscriptHandler.java:360-370). `TranslationManager` translates only the first alternative's text (TranslationManager.java:157-160).

## Behavior notes

1. Immutable pair of `String transcription` and `double confidence`; the single-argument constructor applies `DEFAULT_CONFIDENCE = 1.0` when the service provides no confidence (TranscriptionAlternative.java:30-61).
2. The default 1.0 is indistinguishable from a real full-confidence value, so a service that omits confidence publishes 1.0 to clients (TranscriptionAlternative.java:30, 58-61).
3. No validation exists: any text, including empty, and any double, including out-of-range values, are accepted (TranscriptionAlternative.java:47-51).

## Rust design

`struct TranscriptionAlternative { transcription: String, confidence: f64 }` with the same defaulting constructor, or `Default` via a `with_confidence` helper. `serde` derives live in the handler layer so the struct stays wire-agnostic. Keep fact 2's behavior: do not invent a distinct "unset" state, because the serialized `confidence` must stay 1.0 to match stock output.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

none applies. Two-field value object; allocation happens once per alternative per segment. Checklist (docs/10#5) items 1-6: nothing to remove; no locks, syscalls, or scale hazards.

## Tests and fixtures

No upstream test targets this class; the golden messages of fixture `sip/json-transcript-messages/` pin the serialized shape. Port-level tests: default confidence of 1.0 (facts 1-2), passthrough of out-of-range confidence (fact 3).

## Open questions

none.
