---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java
lang: java
loc: 451
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-si-003]
touchpoints: ["vosk-ws"]
rust_crates: [tokio, tokio-tungstenite, serde_json, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["sip/vosk-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
---
## Purpose

`VoskTranscriptionService` sends participant audio to a local Vosk speech server (one websocket per participant session) and converts Vosk's `partial`/`text` JSON replies into `TranscriptionResult`s. It supports both a streaming path (used by `Transcriber`) and a blocking single-shot path (unused by `Transcriber`, which refuses non-streaming services).

## In the system

`Transcriber` creates one `VoskWebsocketStreamingSession` per participant through `initStreamingSession` (jigasi:src/main/java/org/jitsi/jigasi/transcription/VoskTranscriptionService.java:197-217; caller jigasi:.../transcription/Transcriber.java:792-795 uses the service only for the media device). `Participant.sendRequest` feeds it audio every flush (see `Participant` record, jigasi:.../transcription/Participant.java:698-738). It extends `AbstractTranscriptionService` and inherits the lazy mixer media device (jigasi:.../transcription/AbstractTranscriptionService.java:33-41).

## Behavior notes

1. Config `org.jitsi.jigasi.transcription.vosk.websocket_url`, default `ws://localhost:2700`; read once in the constructor (jigasi:.../transcription/VoskTranscriptionService.java:62-65, 130-134).
2. `isConfiguredProperly` is always true; a wrong URL surfaces only as connect errors (jigasi:.../transcription/VoskTranscriptionService.java:139-142).
3. Language routing: when the config value is a JSON object `{"<lang>": "<url>"}`, each participant's websocket URL is chosen by source language, defaulting to `en`; a missing language logs an error and sets the URL null (jigasi:.../transcription/VoskTranscriptionService.java:103-124, 147-150).
4. Streaming result protocol: each reply JSON holds either `partial` (interim) or `text` (final); empty results are dropped and repeated identical partials are suppressed against `lastResult` (jigasi:.../transcription/VoskTranscriptionService.java:295-316).
5. Each emitted `TranscriptionResult` uses participant `null` (filled by `Participant.notify`), one `UUID` kept across partials and rotated after each final, `Instant.now()` as timestamp, `transcriptionTag` as language, and confidence 1.0 (jigasi:.../transcription/VoskTranscriptionService.java:316-338).
6. `transcriptionTag` defaults to `"en-US"` and is set to the participant's translation language, falling back to source language (jigasi:.../transcription/VoskTranscriptionService.java:204-210, 246-247).
7. On the first audio frame the session sends `{"config" : {"sample_rate" : N}}` using the request's sample rate, then sends raw audio frames as binary (jigasi:.../transcription/VoskTranscriptionService.java:347-363). `end()` sends `{"eof" : 1}` (jigasi:.../transcription/VoskTranscriptionService.java:67, 370-380); `ended()` is `session == null` after close (jigasi:.../transcription/VoskTranscriptionService.java:382-385).
8. `sendSingleRequest` runs a whole request-response cycle inline: it demands `LINEAR` encoding, opens a fresh websocket, sends config+audio+EOF, blocks on a latch, and concatenates every received message into one string joined by `\n` as the single alternative with confidence 0 (jigasi:.../transcription/VoskTranscriptionService.java:159-195, 416-448). Any exception is logged and swallowed (jigasi:.../transcription/VoskTranscriptionService.java:191-194).
9. A `ThreadLocal<JSONParser>` guards against json-simple's non-thread-safe parser, because Jetty dispatches per-session callbacks concurrently (jigasi:.../transcription/VoskTranscriptionService.java:80-98).
10. One `WebSocketClient` per session is created and never stopped; the single-shot path also leaks its client after `awaitClose` (jigasi:.../transcription/VoskTranscriptionService.java:176-179, 261-268).
11. The audio bytes are wrapped, not copied, when sent (`ByteBuffer.wrap`, jigasi:.../transcription/VoskTranscriptionService.java:356).

## Rust design

One task per session in `crates/sip/src/transcription/vosk.rs`: `VoskSession { sink: mpsc::Sender<Bytes>, state: Mutex<VoskSessionState> }` over `tokio-tungstenite`. `VoskSessionState` holds `sample_rate_sent: bool`, `last_partial: String`, `uuid: Uuid`, `tag: String`, and the listener set. Facts 4-5 port exactly: dedupe repeats of the current partial, rotate the UUID on `text`, emit `TranscriptionResult { participant: None, interim }`. Fact 3's language-routed URL becomes a `HashMap<String, String>` parsed once from config, with `None` URL = drop frames and log (match fact 3's behavior). Fact 7's config frame sends on the first audio frame. The single-shot path of fact 8 ports as a `oneshot`-awaited request task instead of a blocking latch. Fix fact 10 by owning one shared `WebSocketClient`-equivalent (a connector) per service instance; `tokio-tungstenite` needs no per-session client object. The emitted result shape must stay identical because downstream `TranscriptionResult` consumers (Transcriber, publishers) are parity-bound.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One connector, no per-session client/server objects | Removes per-participant thread and socket-fd overhead of a fresh `WebSocketClient` (fact 10) | low | Checklist item 4 (docs/10#5): each session owns a Jetty `WebSocketClient` with its own executor; at 10x speakers that is 10x client instances for the same server |
| Parse replies with `serde_json` into a two-variant enum | One allocation-free match per message; no ThreadLocal parser machinery | low | Checklist item 1: upstream allocates a JSONObject tree per message (fact 4/9); the reply shape has exactly two variants (`partial`, `text`) |

Checklist (docs/10#5): 1. per message: JSON tree + result object; enum parse halves that. 2. audio is zero-copy upstream (fact 11) and stays zero-copy. 3. no per-frame locks upstream; none added. 4. one socket per session either way; the table removes the extra client object. 5. at 10x: per-session sockets dominate; that mirrors the Oracle trade-off recorded in the `OracleTranscriptionService` record. 6. none of S1-S9 applies; I/O-bound client.

## Tests and fixtures

No upstream unit test targets this class. Required before the port passes (risk gate): fixture `sip/vosk-ws/` — recorded Vosk server session: config frame, binary audio frames, interleaved `partial` messages (including one exact repeat to pin fact 4 dedupe), a `text` final, `{"eof" : 1}` close. Port-level tests: partial dedupe (fact 4), UUID rotation on final (fact 5), language-routed URL selection with missing language (fact 3), single-shot result string shape (fact 8).

## Open questions

1. Whether Vosk servers expect a specific binary frame size or flush behavior; upstream sends whatever `Participant` flushes. Resolve by replaying the `sip/vosk-ws/` fixture against a stock vosk-server. blocked: replaying the `sip/vosk-ws/` fixture against a stock vosk-server — not answerable statically in this pass
2. `transcriptionTag` uses the translation language as the transcription language tag (fact 6); confirm with upstream issue tracker whether this is intended or a bug before freezing the fixture. blocked: not answerable from the corpus; needs port-time verification

## 