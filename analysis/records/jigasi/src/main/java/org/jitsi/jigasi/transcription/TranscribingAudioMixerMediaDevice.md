---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java
lang: java
loc: 49
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: [tokio, bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperTranscriptionService.java]]"
---
## Purpose

`TranscribingAudioMixerMediaDevice` is the audio mixer that taps every mixed input stream and hands each source's buffers, tagged with the source `ReceiveStream`, to a `ReceiveStreamBufferListener` — in practice, the `Transcriber`.

## In the system

Each `AbstractTranscriptionService` lazily creates one and caches it, wiring the listener at construction (jigasi:.../transcription/AbstractTranscriptionService.java:26-41). `Transcriber.getMediaDevice` passes itself as the listener (jigasi:.../transcription/Transcriber.java:792-795). The gateway session installs the device as the JVB call's default audio device (jigasi:.../TranscriptionGatewaySession.java:175-190). The mixer engine itself (`AudioMixerMediaDevice`, neomedia) is outside `reference/`.

## Behavior notes

1. The class adds one behavior: `super.setReceiveStreamBufferListener(listener)` on top of `AudioMixerMediaDevice`; per-source audio is distinguishable by the `ReceiveStream` SSRC (jigasi:.../transcription/TranscribingAudioMixerMediaDevice.java:39-45, class comment 22-29).
2. The listener callback is `Transcriber.bufferReceived`, which runs on the mixing thread with a 20 ms frame budget (jigasi:.../transcription/Transcriber.java:680-720).

## Rust design

The tap becomes the port's transcription tap point: the mixer emits `(ssrc, Bytes)` frames per source onto the transcriber's audio channel. One tap per session, single consumer; the channel is bounded (R-mx-006). The class itself dissolves into that channel plus the mixer integration; keep the SSRC-tagging semantics of fact 1, since participant routing depends on them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Hand buffers as pool-backed `Bytes` handles, not copies | Zero-copy hop from mixer to transcription path | low | Checklist item 2 (docs/10#5): the buffer crosses one ownership boundary here; a handle avoids a full frame copy per speaker per 20 ms |

Checklist (docs/10#5): 1. zero allocations if pooled. 2. one boundary, keep it copy-free. 3. bounded channel handoff, no lock. 4. no syscalls. 5. at 10x speakers this hop multiplies per frame; a copy here doubles mixer memory bandwidth. 6. S1 (buffer pools) applies conceptually via shared `bytes` crates; measure on the mixer record.

## Tests and fixtures

No upstream test exists. The tap is exercised through the `sip/transcription-session/` fixture: two source SSRCs must arrive tagged correctly (fact 1-2).

## Open questions

1. `AudioMixerMediaDevice`'s exact listener dispatch (which thread, whether buffers are reused after the call returns) is `unverified` here — it lives in libjitsi/neomedia, outside `reference/`. Resolve before choosing handle lifetimes in the port. blocked: needs live capture or deployment survey — not statically answerable

## 