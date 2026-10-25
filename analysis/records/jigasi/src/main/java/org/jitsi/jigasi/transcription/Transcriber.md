---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/Transcriber.java
lang: java
loc: 946
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-mx-006, R-pr-001]
touchpoints: ["transcription-status@jabber:client", "transcription-language@jabber:client", "translation-language@jabber:client"]
rust_crates: [tokio, tracing, bytes]
perf_items: 3
tests_to_port: []
fixtures_needed: ["sip/transcription-session/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SilenceFilter.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcript.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranslationService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionEventListener.java]]"
---
## Purpose

`Transcriber` coordinates one transcription session. It tracks participants by identifier, routes each incoming audio packet to the owning participant by SSRC, owns the audio-worker thread, and fans results and lifecycle events out to listeners. Deep walkthrough: [Transcriber-notes.md](Transcriber-notes.md).

## In the system

`TranscriptionGatewaySession` constructs it once per session with the service and `CallContext` (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:141-149). The session calls it on MUC member join/leave/update, on conference-member join (for SSRC binding), and on stop (jigasi:.../TranscriptionGatewaySession.java:326-329, 355, 620-621, 293, 312). It implements `ReceiveStreamBufferListener`; the audio mixer's `TranscribingAudioMixerMediaDevice` pushes mixed-source buffers into `bufferReceived` (jigasi:.../Transcriber.java:691-720, jigasi:.../transcription/AbstractTranscriptionService.java:33-41). The session maps fired `TranscriptEvent`s to `transcription-status` presence (jigasi:.../TranscriptionGatewaySession.java:755-776).

## Behavior notes

1. One-way state machine `NOT_STARTED -> TRANSCRIBING -> (FINISHING_UP | FINISHED)`; `start()` once, `stop()` once, `finish()` is terminal (jigasi:.../Transcriber.java:80-109, 489-512, 518-553).
2. The constructor rejects services without streaming recognition and throws `IllegalArgumentException` (jigasi:.../Transcriber.java:208-212).
3. Participants live in a `HashMap` keyed by the JID resource part; `maybeAddParticipant` is `computeIfAbsent` under the map lock (jigasi:.../Transcriber.java:120, 308-315).
4. `updateParticipant` reads `TranscriptionLanguageExtension` and `TranslationLanguageExtension` from the member's last MUC presence and updates source and target languages (jigasi:.../Transcriber.java:334-368). Target-language changes re-count languages in `TranslationManager` (jigasi:.../Transcriber.java:422-435).
5. `start()` creates the single-thread `executorService` that drains all participant audio work, then fires the transcript `START` event and bumps stats (jigasi:.../Transcriber.java:496-506).
6. `stop(null)` goes to `FINISHING_UP` and checks completion; `stop(reason)` goes straight to `FINISHED` and calls `failed(reason)` on every listener; both notify `ActionServicesHandler` (jigasi:.../Transcriber.java:518-553).
7. `bufferReceived` runs on the audio-mixing thread with a 20 ms budget. It masks the SSRC to unsigned, finds the participant by a linear scan under the map lock, and hands the buffer over only when the participant has a valid source language (jigasi:.../Transcriber.java:691-720, 729-743).
8. `checkIfFinishedUp` flips `FINISHING_UP` to `FINISHED` and calls `completed()` on all listeners once every participant reports complete (jigasi:.../Transcriber.java:801-828).
9. `notify(result)` fans a `TranscriptionResult` out to all `TranscriptionListener`s (jigasi:.../Transcriber.java:852-858). Listener lists are plain `ArrayList`s mutated without synchronization (jigasi:.../Transcriber.java:143-150, 628-631).
10. `getMediaDevice` delegates to the service, which lazily builds the mixer device wired to `this` as buffer listener (jigasi:.../Transcriber.java:792-795, jigasi:.../transcription/AbstractTranscriptionService.java:33-41).
11. Silence filtering is config-gated (`org.jitsi.jigasi.transcription.FILTER_SILENCE`, default off) and off entirely when the service disables it (jigasi:.../Transcriber.java:66-72, 930-935).
12. Translation is config-gated (`...ENABLE_TRANSLATION`, default off); the service class comes from `...translationService` or defaults to `GoogleCloudTranslationService` (jigasi:.../Transcriber.java:54-60, 243-270).
13. Bug: `getRoomUrl()` returns `roomName`, not `roomUrl` (jigasi:.../Transcriber.java:884-887).

## Rust design

One `Transcriber` actor task per session (docs/07 runtime model). It owns `participants: HashMap<String, ParticipantHandle>`, an `ssrc_index: HashMap<u32, String>` built when a `ConferenceMember` binds an SSRC, the `Transcript`, and the listener sets. Commands arrive on one `mpsc` channel: `Join`, `MaybeAdd`, `UpdatePresence { source_lang, target_lang }`, `Left`, `FlushBuffer`, `Audio { ssrc, bytes }`, `Start`, `WillStop`, `Stop(reason)`, `Result(...)`. The single-thread `executorService` (fact 5) becomes one dedicated worker task fed by a bounded channel; per-participant ordering holds because audio for one participant is enqueued in arrival order (R-mx-006).

State becomes `enum TranscriberState { NotStarted, Transcribing, FinishingUp, Finished }` with total matches for facts 1, 6, 8. `stop(null)` vs `stop(reason)` becomes `StopMode::Drain` vs `StopMode::Fail(reason)`. The presence-language parsing of fact 4 moves to the session layer; the transcriber receives plain `Option<String>` languages. Fact 13 is fixed in the port; `room_url` gets its own field. Wire parity note: the fired event set and the `transcription-status` ON/OFF mapping must stay identical so stock clients keep showing the transcribing indicator (docs/04, jitsi-xmpp-extensions TranscriptionStatusExtension record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the SSRC linear scan with an `ssrc -> id` index | O(1) lookup per packet; removes the 20 ms-budget scan that degrades with participant count | low | Checklist item 1/5 (docs/10#5): `findParticipant` scans every participant per audio frame (fact 7); at 10x participants this scan is the first thing to break |
| Command channel instead of per-packet `execute(() -> ...)` lambdas | One allocation-free enqueue per frame; backpressure visible | low | Checklist item 1/3: `Participant.buffer` allocates a lambda per packet on the mixer thread (jigasi:.../transcription/Participant.java:617); the channel moves that off the mixer thread |
| Listener fan-out off the mixer thread | `notify` walks listeners synchronously (fact 9); a broadcast channel keeps the mixer thread free | medium | Checklist item 3: listener count times per-result work runs inside the 20 ms window upstream |

Checklist (docs/10#5): 1. per packet: one lambda allocation plus a locked scan; index + channel makes both zero. 2. copies: none here; bytes pass through to `Participant`. 3. locks: the `participants` monitor is taken per packet and per membership change; the actor removes it. 4. syscalls: none; sockets live in the service. 5. at 10x: the linear scan and the single shared audio thread break first. 6. techniques: none of S1-S9 applies directly; this is control code, but R-mx-006 ordering must hold.

## Tests and fixtures

No upstream test covers this class; `src/test/java/org/jitsi/jigasi/` holds only call-level tests (`CallsHandlingTest`). Written reason per docs/11 section 3.1 rule 2: port-level tests replace them. Required before the port passes: fixture `sip/transcription-session/` — a recorded audio-packet and event sequence covering start -> join -> audio frames (two SSRCs, one unknown SSRC) -> will-stop -> drain -> finished. Port-level tests: state machine totality (fact 1), unknown-SSRC warning without panic (fact 7), `stop(reason)` fan-out of `failed` (fact 6), completion flip on last participant (fact 8).

## Open questions

1. `ActionServicesHandler` semantics (what actions fire on START/END) sit in `org.jitsi.jigasi.transcription.action`; that package is a later record. Marked `unverified` here; resolve when writing that record. blocked: deferred by design — resolve writing that record
2. Whether `checkIfFinishedUp` can run before `stop()` set `FINISHING_UP` through a racing `completed()` from a participant (jigasi:.../Transcriber.java:801-803 guards on state, so it looks safe; confirm with a fixture replay). blocked: not answerable from the corpus; needs port-time verification

## 