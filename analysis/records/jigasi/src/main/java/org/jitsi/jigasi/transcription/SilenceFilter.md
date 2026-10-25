---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/SilenceFilter.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/SilenceFilter.java
lang: java
loc: 128
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: []
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/vad-segments/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
---
## Purpose

`SilenceFilter` wraps a webrtc voice-activity detector. Per participant, it decides which 20 ms audio segments carry speech, drops silent ones, and exposes the merged 200 ms window when speech starts.

## In the system

Constructed per participant only when the transcriber's `FILTER_SILENCE` config is on and the service allows it (jigasi:.../transcription/Transcriber.java:930-935, jigasi:.../transcription/Participant.java:175-178). Used inside `Participant.buffer` on the transcription worker thread (jigasi:.../transcription/Participant.java:617-641). The VAD engine is the external `org.jitsi.webrtcvadwrapper` library (import at jigasi:.../transcription/SilenceFilter.java:20-21).

## Behavior notes

1. Tuning: VAD mode 1 (least aggressive), 48000 Hz input, 20 ms segments, a 200 ms window (10 segments), and a silence threshold of 8 non-speech segments out of 10 (jigasi:.../transcription/SilenceFilter.java:34-57).
2. `giveSegment` wraps the bytes, advances the detector, and shifts `previousSegmentWasSpeech <- isCurrentlySpeech` (jigasi:.../transcription/SilenceFilter.java:85-93).
3. `shouldFilter()` is true when the current window is not speech (jigasi:.../transcription/SilenceFilter.java:111-114).
4. `newSpeech()` detects the silence-to-speech rising edge between the last two segments (jigasi:.../transcription/SilenceFilter.java:123-126).
5. `getSpeechWindow()` merges the detector's retained segments into one byte array; the caller sends it in place of the single frame on a speech onset (jigasi:.../transcription/SilenceFilter.java:100-105, jigasi:.../transcription/Participant.java:627-632).

## Rust design

`struct SilenceFilter` owned by each participant's audio state in the worker task: a ring of the last 10 segment verdicts plus the webrtc VAD state. The 20 ms/48 kHz/16-bit frame contract matches the 1920-byte frames of `Participant` (jigasi:.../transcription/Participant.java:46-66). The engine: webrtc's C VAD is the upstream behavior; a Rust port should bind the same webrtc-vad algorithm rather than substitute a different detector, because the 8/10 threshold semantics (fact 1) were tuned against it. Candidate crate: `webrtc-vad` — API fit `unverified`; if unusable, port the VAD algorithm. Keep the rising-edge and window semantics of facts 3-5 exactly: they decide which audio reaches the service and therefore transcript quality.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return a window view over a segment ring instead of merging bytes per speech onset | Removes one full 200 ms copy per utterance start per speaker | low | Checklist item 2 (docs/10#5): `getSpeechWindow` merges retained segments into a fresh array (fact 5); a ring of `Bytes` frames can hand the same audio as slices |

Checklist (docs/10#5): 1. one segment wrapper per frame upstream; the port keeps zero extra allocations per frame. 2. one merge copy per speech onset; see table. 3. none; single-owner state. 4. none; pure CPU. 5. at 10x speakers: VAD CPU per 20 ms frame dominates; mode 1 is the cheap setting (fact 1). 6. none of S1-S9 applies.

## Tests and fixtures

No upstream unit test exists. Required: fixture `sip/vad-segments/` — a PCM segment sequence with speech/silence boundaries and the expected shouldFilter/newSpeech verdicts per segment, plus the window bytes for each onset (facts 1-5). Port-level tests: rising edge fires exactly once per onset; 8-of-10 silence rule; window content equals the merged segments.

## Open questions

1. `ByteSignedPcmAudioSegment` assumptions (sample width, endianness, exact 20 ms length) are in the external webrtcvadwrapper library and `unverified` here; confirm against the fixture audio before porting. blocked: not answerable from the corpus; needs port-time verification
2. Behavior when a segment is not exactly 1920 bytes (odd frame from the mixer) — `unverified`; the port must define it explicitly. blocked: not answerable from the corpus; needs port-time verification

## 