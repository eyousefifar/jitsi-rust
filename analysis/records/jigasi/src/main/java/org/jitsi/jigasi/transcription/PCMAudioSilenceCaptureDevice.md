---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceCaptureDevice.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceCaptureDevice.java
lang: java
loc: 397
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: adapt
risk: medium
requirements: [R-mx-006]
touchpoints: []
rust_crates: [tokio, bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
---
## Purpose

`PCMAudioSilenceCaptureDevice` is a push capture device that emits silence as audio media. The audio mixer needs a ticking clock source; this device provides it, optionally producing real zero-filled 20 ms frames in 16 kHz PCM.

## In the system

`PCMAudioSilenceMediaDevice.createCaptureDevice` constructs it with `clockOnly=false` (jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:29-32). It extends neomedia's `AbstractPushBufferCaptureDevice`; the `clockOnly=true` variant is the libjitsi-style clock tick used elsewhere in neomedia (class comment at jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:73-81). The file is a local copy of libjitsi's `AudioSilenceCaptureDevice`, brought in to override the audio format (comment at jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:31-41).

## Behavior notes

1. Supported format is hardcoded: LINEAR, 16000 Hz, 16-bit, 1 channel, little-endian, signed (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:57-71).
2. `clockOnly` devices produce zero-length reads; normal devices produce one frame per tick of `channels * rate/50 * bits/8` bytes = 640 bytes at 16 kHz mono, zero-filled (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:183-211).
3. The stream runs a dedicated daemon thread started in `start()` and joined in `stop()` with wait/notify handoff (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:335-395).
4. The thread loop is a self-correcting 20 ms clock: it computes the sleep to the next tick from `System.currentTimeMillis()`, ticks by advancing the target time 20 ms, and calls `transferData` on tick; the comment notes wall-clock adjustments can break it (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:217-327, note at 235-237).
5. Thread priority is raised to the audio priority before looping (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:227).
6. Stop is race-safe: the loop re-checks under the stream monitor that it still owns `thread` and `started`, and the finally block clears them and notifies waiters (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:279-289, 315-326).
7. Exceptions thrown by the transfer handler are swallowed except `ThreadDeath` (jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:300-310).

## Rust design

Decision `adapt`: the port has no FMJ `PushBufferStream` machinery. The semantics to keep are facts 2 and 4 — a 20 ms pacing source for the transcription mixer that never delivers real content. In `crates/sip`, the mixer ticker is a `tokio::time::interval` task (monotonic, fixing fact 4's wall-clock fragility) that emits either zero-length ticks or pooled 640-byte zero frames on the mixer input channel. The format contract (fact 1) lives in the tap type. The thread lifecycle of facts 3 and 6 collapses into task spawn and `CancellationToken` drop. `decision` is `adapt` rather than `port` because the JVM threading machinery is the implementation, not the behavior; the observable behavior is "silence at 16 kHz, 20 ms, forever, until stopped".

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static zero frame: allocate one zeroed 640-byte buffer and clone or reference it per tick | Removes a fill per tick per device | low | Checklist item 1 (docs/10#5): `Arrays.fill` runs per 20 ms tick (fact 2); the data is constant zeros |
| Monotonic interval instead of wall-clock drift correction | No catch-up bursts after NTP steps | low | Checklist item 5: upstream warns system-time changes break the clock (fact 4); a burst of ticks would flood the mixer |

Checklist (docs/10#5): 1. one buffer per tick upstream, zero pooled downstream. 2. no copies. 3. one timer task, no locks. 4. no syscalls beyond the timer. 5. at 10x sessions each mixer has one such device, so cost is one timer per session — fine. 6. S7 (timer batching) applies at the bridge level, not here.

## Tests and fixtures

No upstream test exists. Covered inside `sip/transcription-session/`: the mixer must receive 20 ms-spaced zero frames at the 16 kHz format when no participant audio flows (facts 1-2), and stop must terminate the ticker promptly (facts 3, 6). Port-level tests: tick cadence under load, prompt cancellation, frame contents all-zero.

## Open questions

1. Whether any code path uses `clockOnly=true` with this class (the constructor takes the flag, but the only in-repo construction passes false, jigasi:.../transcription/PCMAudioSilenceMediaDevice.java:31); `unverified` beyond a repo grep. blocked: not answerable from the corpus; needs port-time verification
2. `AbstractCodec2.validateByteArraySize` semantics (reuse vs reallocate of the buffer array) are in neomedia, outside `reference/`; `unverified` here. blocked: not answerable from the corpus; needs port-time verification

## 