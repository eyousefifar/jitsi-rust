---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/Participant.java
lang: java
loc: 816
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-mx-006, R-pr-001]
touchpoints: ["transcription-request@jabber:client", "transcription-language@jabber:client"]
rust_crates: [tokio, bytes, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/transcription-session/", "sip/participant-identity/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/SilenceFilter.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/IdentityPacketExtension.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/WhisperWebsocket.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranslationManager.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
---
## Purpose

`Participant` is one transcribed speaker. It binds a MUC identity to an audio SSRC, buffers that speaker's PCM locally, optionally filters silence, and pushes 500 ms chunks into a streaming recognition session. It also resolves the identity fields (name, email, avatar, id) that the JSON transcript publishers emit. Deep walkthrough: [Participant-notes.md](Participant-notes.md).

## In the system

Only `Transcriber.maybeAddParticipant` constructs it, inside the participants-map lock (jigasi:.../transcription/Transcriber.java:308-315). The gateway session drives it through the transcriber: member join/leave, presence updates (languages), conference-member join (SSRC), and mute flush (jigasi:.../TranscriptionGatewaySession.java:326-329, 355, 394, 451). It implements `TranscriptionListener`; each streaming session reports results back through it (jigasi:.../transcription/Participant.java:508-526, 573-595).

## Behavior notes

1. Buffer sizing: 1920 bytes per 20 ms frame (48 kHz, 16-bit, mono); the local buffer holds 25 frames, 500 ms of audio (jigasi:.../transcription/Participant.java:46-71).
2. `giveBuffer` runs on the mixing thread; it captures the `AudioFormat` on the first frame and immediately hops to `Transcriber.executorService` (jigasi:.../transcription/Participant.java:554-571).
3. Buffering: audio goes into the `ByteBuffer`; when less than one frame of space remains, the whole buffer array is sent and cleared; on overflow the current frame is sent directly (jigasi:.../transcription/Participant.java:613-660).
4. Silence path: when a `SilenceFilter` exists, each segment goes through it; silent segments are dropped; on a silence-to-speech edge the buffer is cleared and the whole 200 ms speech window is sent instead (jigasi:.../transcription/Participant.java:617-641, jigasi:.../transcription/SilenceFilter.java:100-126).
5. `sendRequest` wraps audio in a `TranscriptionRequest(audio, audioFormat, sourceLocale)` and sends it on the session for the participant's language key; if the session ended, it re-initializes one; without stream support it falls back to `sendSingleRequest` (jigasi:.../transcription/Participant.java:698-738).
6. `joined()` reuses a live session per language key or opens a new one; `left()` ends it (jigasi:.../transcription/Participant.java:508-539). The key is the source language when the service supports language routing, else the constant `"global"` (jigasi:.../transcription/Participant.java:348-355).
7. `notify(result)` stamps `this` as the result's participant and forwards to the transcriber; `completed()` marks the participant done and re-checks transcriber completion; `failed(reason)` marks done and stops the whole transcriber (jigasi:.../transcription/Participant.java:573-595).
8. SSRC: `getSSRC()` masks `confMember.getAudioSsrc()` with `0xffffffffL`; before a conference member binds, it is `-1` (jigasi:.../transcription/Participant.java:83, 415-422, 756-761).
9. `isRequestingTranscription` reads `TranscriptionRequestExtension` from the member's last presence and parses its text as a boolean (jigasi:.../transcription/Participant.java:784-797). It casts `chatMember` to `ChatRoomMemberJabberImpl` without an instanceof check and would throw `ClassCastException` for other members (790-794).
10. Display name falls back to `"Fellow Jitser"` when no chat member or display name exists (jigasi:.../transcription/Participant.java:78, 212-226).
11. Avatar resolution order: identity-presence `avatar-url`, member avatar url, gravatar from the md5 of the email, meeple from `avatar-id` md5, meeple from the identifier (jigasi:.../transcription/Participant.java:89-98, 249-298).
12. `incrementSentStats` divides bytes by 1920 (48 kHz) or 640 (16 kHz for Whisper and Oracle) and bumps the per-service millisecond counters (jigasi:.../transcription/Participant.java:662-689).
13. `flushBuffer()` sends the current buffer contents and clears it; the session calls it when presence shows the participant muted (jigasi:.../transcription/Participant.java:799-805, jigasi:.../TranscriptionGatewaySession.java:371-399).

## Rust design

`struct Participant` owned by the transcriber worker task, not shared: `id: String`, `ssrc: Option<u32>`, `identity: ParticipantIdentity` (name/email/avatar/id fields resolved from stored MUC presence snapshot), `audio: AudioBuffer`, `sessions: HashMap<Option<String>, SessionHandle>`, `languages: SourceLanguage/TargetLanguage`, `completed: bool`. The `ByteBuffer` becomes a fixed `Vec<u8>` scratch of 48000 bytes owned by the worker; `bytes::BytesMut` where a shared view must cross to the service.

The audio path is one `enum ParticipantCmd { Audio(Bytes), Flush }` stream per participant consumed by the same worker, preserving the upstream single-thread ordering (fact 2; R-mx-006). Fact 3's overflow branch sends only the current frame and silently drops the 500 ms already buffered — the port should send buffered-then-current instead; this is a bug fix, safe because results are per-utterance and interim. The boolean request check (fact 9) moves to the session layer, which already holds typed presence; the `ClassCastException` hazard disappears.

Identity fields (facts 10-11) port as data resolved once per presence snapshot; they feed the JSON publisher keys `name`, `id`, `email`, `avatar_url` (jigasi:.../transcription/LocalJsonTranscriptHandler.java:166-198). Fixture `sip/participant-identity/` pins that JSON.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Drop the per-packet lambda: feed the worker through a channel with one `Bytes` handle | Zero allocation per frame on the mixing thread | low | Checklist item 1/3 (docs/10#5): `buffer` allocates a closure per frame upstream (fact 2-3) |
| Send speech windows as borrowed slices into a pool | Removes the `getSpeechWindow()` merge copy on every speech onset | medium | Checklist item 2: the window merge allocates a fresh array per speech start (jigasi:.../transcription/SilenceFilter.java:100-105); one per utterance, so gain is small but real |

Checklist (docs/10#5): 1. one closure per frame; the port makes it zero. 2. two copies per flush window (merge, then buffer put); keep one. 3. work runs on the shared single thread by design; keep it off the mixer thread. 4. syscalls: none here; the service owns IO. 5. at 10x speakers: the shared transcriber worker saturates first, then stats string compares (fact 12) show in profiles. 6. techniques: none of S1-S9 applies; this is not the bridge packet path.

## Tests and fixtures

No upstream test covers this class (same reason as the Transcriber record). Required: fixture `sip/transcription-session/` (shared with Transcriber) must exercise buffering flush at 500 ms, mute flush, and silence-edge window send; fixture `sip/participant-identity/` pins the participant JSON block the remote publisher emits (facts 10-11). Port-level tests: buffer flush threshold (fact 3), re-establish ended session (fact 5), failed() stops the transcriber (fact 7), boolean parse of the request extension including junk text (fact 9).

## Open questions

1. `Util.stringToMD5hash` semantics for the gravatar/meeple urls (jigasi:.../transcription/Participant.java:280, 291): encoding and case are `unverified` here; resolve from `jigasi:src/main/java/org/jitsi/jigasi/util/Util.java` before pinning `sip/participant-identity/`. blocked: not answerable from the corpus; needs port-time verification
2. `sessions` map growth: keys are language strings; a participant changing target language repeatedly adds stale keys only via `joined()` re-entry — confirm no leak with a presence-churn fixture. blocked: not answerable from the corpus; needs port-time verification

## 