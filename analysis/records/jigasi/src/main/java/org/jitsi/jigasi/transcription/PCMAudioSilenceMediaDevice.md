---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java
lang: java
loc: 54
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: [R-pr-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceCaptureDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java]]"
---
## Purpose

`PCMAudioSilenceMediaDevice` is the 16 kHz-PCM variant of the silence media device that transcription services feed into the audio mixer. It exists so jigasi can override the capture format without patching libjitsi.

## In the system

`OracleTranscriptionService.getMediaDevice` wraps it in `TranscribingAudioMixerMediaDevice` (jigasi:.../transcription/OracleTranscriptionService.java:54-62); `WhisperTranscriptionService` does the same (jigasi:.../transcription/WhisperTranscriptionService.java:48). It extends libjitsi's `AudioSilenceMediaDevice`, which lives outside `reference/` (import at jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:20).

## Behavior notes

1. Its capture device is `PCMAudioSilenceCaptureDevice(false)` — a real 20 ms silence source, not clock-only (jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:29-32).
2. `createPlayer` returns null in both the device and its `AudioMediaDeviceSession`, disabling playback rendering (jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:34-48).
3. Direction is SENDRECV, unlike the base device's capture-only default; the exact base value is in libjitsi and `unverified` here (jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:50-53).

## Rust design

No direct counterpart: in the Rust port the mixer takes decoded audio frames directly. The role of this class is a format contract — "the transcription tap emits 16 kHz, 16-bit, mono PCM" (fact 1) — which becomes the frame type of the transcription tap in `crates/sip`. Record the contract; drop the class.

## Performance opportunities

None applies. The class holds configuration, not data (docs/10#5 checklist items 1-6 all empty of per-item work).

## Tests and fixtures

No upstream test exists; the class is three overrides. Covered by the `sip/transcription-session/` fixture: frames entering the transcription path must be 16 kHz mono PCM (fact 1).

## Open questions

1. Base-class behavior (`AudioSilenceMediaDevice`, libjitsi/neomedia) is outside `reference/`; the SENDRECV consequence for the mixer is `unverified` until a captured mixer trace exists. blocked: needs live capture or deployment survey — not statically answerable

## 