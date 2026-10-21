---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java
lang: java
loc: 51
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs yet; see STATE.md doc-gap note
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
---

## Purpose

`AbstractTranscriptionService` is the shared base of every transcription backend. It owns the lazy audio mixer device that taps conference audio into the backend and the silence-filter opt-out flag.

## In the system

`Transcriber` asks its service for the media device once per session and passes itself as the buffer listener (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:792-794); the session exposes the same device to the transcript recorder (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:186, 250). `Transcriber` also consults `disableSilenceFilter` before applying `SilenceFilter` (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:934). Subclasses: Google, Oracle, Vosk, Whisper services; Whisper and Oracle override `getMediaDevice`, and Whisper overrides `disableSilenceFilter` to true (jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java:48-60; OracleTranscriptionService.java:54).

## Behavior notes

1. The mixer device is created lazily and cached in the service instance, wrapping an `AudioSilenceMediaDevice` with a `TranscribingAudioMixerMediaDevice` that feeds the listener (AbstractTranscriptionService.java:33-41). The lazy init is unsynchronized; a race would only create a second device (`unverified` harm, upstream accepts it).
2. `disableSilenceFilter` defaults to false, so all services except Whisper run the silence filter (AbstractTranscriptionService.java:47-50; WhisperTranscriptionService.java:59-60).
3. The device is per service instance, and services are per session, so the tap is per transcription session (`unverified` instance count; services are constructed per session by `TranscriptionGatewaySession`).

## Rust design

A `TranscriptionService` trait in the `sip` crate carries the same surface as the `TranscriptionService` interface: capability flags, single-request, streaming-session factory, `is_configured_properly`, plus `media_tap()` and `disable_silence_filter()`. The mixer device becomes the transcriber's audio mixer task (see the `TranscribingAudioMixerMediaDevice` record); the service holds a handle to it, not the device itself. Fact 1's lazy creation collapses into construction, since the Rust session builds the service after it knows the mixer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Checklist (docs/10#5): 1-2. no allocations or copies here. 3. one lazy init race, removed in the port as a design choice (see Rust design), not an accepted optimization. 4. no syscalls. 5. at 10x: nothing in this file scales. 6. no docs/10 technique applies; this file never touches data in bulk.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Port-level tests: silence-filter flag defaults per service (fact 2), media tap routes buffers to the listener (fact 1, with a mock backend). No fixtures needed.

## Open questions

none
