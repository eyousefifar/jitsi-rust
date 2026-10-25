---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java
lang: java
loc: 387
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-pr-001, R-fc-001]
touchpoints: ["oracle-realtime-ws"]
rust_crates: [tokio, tokio-tungstenite, serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/oracle-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/PCMAudioSilenceMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscribingAudioMixerMediaDevice.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClientListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleServiceDisruptionException.java]]"
---
## Purpose

`OracleTranscriptionService` sends participant audio to Oracle Cloud Infrastructure's realtime speech service over one websocket per recognition session and converts OCI result messages into `TranscriptionResult`s.

## In the system

`Transcriber` calls it through the `TranscriptionService` interface; `Participant.joined`/`sendRequest` open and drive sessions (jigasi:.../transcription/Participant.java:508-539, 698-738). `TranscriptionGatewaySession` checks `isConfiguredProperly` before joining and leaves with a room message when false (jigasi:.../TranscriptionGatewaySession.java:201-218). The websocket client itself is `OracleRealtimeClient` in the `oracle` subpackage (jigasi:.../transcription/OracleTranscriptionService.java:230-233).

## Behavior notes

1. Its media device is `TranscribingAudioMixerMediaDevice` over `PCMAudioSilenceMediaDevice`, which forces 16 kHz PCM into the transcription path (jigasi:.../transcription/OracleTranscriptionService.java:54-62, jigasi:.../transcription/PCMAudioSilenceCaptureDevice.java:57-71).
2. Config: `...oci.websocketUrl` (default `ws://localhost:8000/ws`), `...oci.configFile` (default `~/.oci/config`), `...oci.compartmentId` (required; missing marks the service not configured), and `...oci.finalThresholdMs`/`...oci.interimThresholdMs` (both default 500) (jigasi:.../transcription/OracleTranscriptionService.java:75-118, 125-136).
3. Authentication resolves once per session construction: the OCI config file first, then the instance-principal provider as fallback; failure marks the service not configured (jigasi:.../transcription/OracleTranscriptionService.java:138-162).
4. Stream recognition yes; language routing no; single-shot requests log a warning and do nothing; `supportsFragmentTranscription` false (jigasi:.../transcription/OracleTranscriptionService.java:164-187).
5. `initStreamingSession` returns a fresh `OracleStreamingSession` per call — one per participant per language key (jigasi:.../transcription/OracleTranscriptionService.java:190-194, jigasi:.../transcription/Participant.java:508-526).
6. Session construction runs `setupAuthProvider()` and generates a time-based UUID per transcription utterance (jigasi:.../transcription/OracleTranscriptionService.java:223-239).
7. `connect` is lazy on the first `sendRequest`: it sets the language from the request locale, builds `RealtimeParameters` with both silence thresholds, and opens the websocket; concurrent-entry and already-connected guards use plain boolean fields (jigasi:.../transcription/OracleTranscriptionService.java:241-267).
8. `sendRequest` drops audio while connecting or ending; otherwise `client.sendAudioData(request.getAudio())` (jigasi:.../transcription/OracleTranscriptionService.java:269-293).
9. `end` sets `sessionEnding` and closes the client; `ended()` reports it (jigasi:.../transcription/OracleTranscriptionService.java:296-314).
10. `onResult` takes the first transcription of the message, trims it, and notifies listeners with `new TranscriptionResult(null, transcriptionId, sessionStart+startMs, !isFinal, languageCode, 1.0, alternative)`; after a final, a new utterance UUID is generated (jigasi:.../transcription/OracleTranscriptionService.java:341-367).
11. The `null` participant in fact 10 is filled by `Participant.notify`, because the session listener is the participant itself (jigasi:.../transcription/Participant.java:573-580).

## Rust design

`struct OracleTranscriptionService` in `crates/sip/src/transcription/oracle.rs` holding config and a session factory. `OracleStreamingSession` becomes a task pair: a sink half that forwards `Bytes` audio frames over a `tokio-tungstenite` websocket, and a reader half that parses OCI `RealtimeMessageResult` JSON and emits `TranscriptionResult`s to the participant. State: `enum SessionState { Idle, Connecting, Open { language: String }, Ending, Ended }` replacing the loose booleans of fact 7 (the upstream `isConnecting` field is set false even on failure at 258-266, so a failed connect lets the next sendRequest retry). The lazy connect, thresholds, 16 kHz expectation, and result mapping of facts 6-10 port exactly; the result `participant` stays `None` at the service layer per fact 11. Wire shapes of the OCI protocol belong to the `OracleRealtimeClient` record; fixture `sip/oracle-ws/` pins them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One reusable websocket connection with per-message language routing instead of one socket per participant session | Fewer TLS handshakes and socket fds at 10x speakers | high | Checklist item 4 (docs/10#5): every participant session opens its own websocket on first frame (fact 7); 100 speakers = 100 sockets. Only do this if OCI accepts multiplexed languages; verify before designing |

Checklist (docs/10#5): 1. one `TranscriptionRequest` allocation per 500 ms flush, fine. 2. audio bytes are handed to the client once. 3. no locks beyond the session booleans. 4. one websocket per session is the syscall cost; see table. 5. at 10x: sockets and OCI-side sessions multiply linearly. 6. none of S1-S9 applies; this is a network client, not the media path.

## Tests and fixtures

No upstream unit test exists. Required before the port passes (risk:high gate): fixture `sip/oracle-ws/` — a recorded OCI realtime session (connect message, ack, partial result, final result, close codes) plus an audio-frame sequence with expected `TranscriptionResult`s. Port-level tests: lazy connect and retry after failed connect (fact 7), audio drop while connecting/ending (fact 8), final-result UUID rotation (fact 10), unconfigured-service refusal (fact 2-3).

## Open questions

1. The OCI websocket message schema lives in `oracle/OracleRealtimeClient.java` and the OCI SDK model classes, not this file; its exact wire shapes are `unverified` here and belong to that record. blocked: needs live capture or deployment survey — not statically answerable
2. Whether `languageCode` should update on locale change mid-session; upstream pins it at connect time (fact 7), so a participant language change mid-session sends audio under the old language. Confirm against the `TranscriptionLanguageExtension` update path. blocked: not answerable from the corpus; needs port-time verification

## 