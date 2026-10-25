---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/GoogleCloudTranscriptionService.java
lang: java
loc: 1145
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-si-003]
touchpoints: []
rust_crates: [tokio, tonic, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["google-stt/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptionService.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionRequest.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionResult.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/stats/Statistics.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionAlternative.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptionService.java]]"
---
## Purpose

`GoogleCloudTranscriptionService` streams conference audio to the Google Cloud Speech-to-Text API and converts the responses into `TranscriptionResult` events, including interims. It emulates an indefinite streaming session over Google's 60-second stream limit by chaining bidi gRPC streams, and it owns the cost accounting that the `total_transcriber_*` stats report. Deep walkthrough: [GoogleCloudTranscriptionService-notes.md](GoogleCloudTranscriptionService-notes.md).

## In the system

`Transcriber` refuses any service without stream recognition, so this service's streaming path is the one that runs (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:206-211). `Transcriber` creates one `StreamingRecognitionSession` per participant (GoogleCloudTranscriptionService.java:364-370), feeds audio requests per chunk, and registers `TranscriptionListener`s that receive results (GoogleCloudTranscriptionService.java:496-500). Final results also feed `ActionServicesHandler` for command handling (GoogleCloudTranscriptionService.java:1062-1068). Cost counters land in `Statistics` (GoogleCloudTranscriptionService.java:574, 586).

## Behavior notes

1. A fixed table of 87 BCP-47 tags defines support; a tag outside it throws and counts a `total_transcriber_connection_errors` (GoogleCloudTranscriptionService.java:58-147, 194-210).
2. Capabilities: fragment transcription true, stream recognition true, language routing false — Google picks the language from the request locale, one language per participant session (GoogleCloudTranscriptionService.java:215-218, 373-382).
3. Config: `org.jitsi.jigasi.transcription.google_model` selects the STT model, default `latest_long` (GoogleCloudTranscriptionService.java:179-185, 283-287). `isConfiguredProperly` probes `GoogleCredentials.getApplicationDefault` (GoogleCloudTranscriptionService.java:295-307).
4. `RecognitionConfig` per request: LINEAR16 encoding only, sample rate from the audio format, language tag from the request locale, max alternatives 0 (GoogleCloudTranscriptionService.java:161, 244-277). The speech-context phrase boost is a silent no-op upstream: both stream pipelines in `addSpeechContexts` lack terminal operations, so phrases are never collected nor added (GoogleCloudTranscriptionService.java:390-401).
5. `sendSingleRequest` builds a fresh `SpeechClient` per call and joins results with `toString()`, not the transcript text (GoogleCloudTranscriptionService.java:322-346); it is not the path `Transcriber` uses.
6. Streaming session per participant: one `SpeechClient`, one single-thread executor that serializes all sends, and a request manager that holds at most one bidi stream at a time behind a lock (GoogleCloudTranscriptionService.java:432, 443-445, 603-661).
7. Stream chaining: before each send, if summed audio plus this chunk reaches 60 s, the current stream completes and a fresh one opens on the next chunk; the first request of a stream carries only the config, all later requests only audio (GoogleCloudTranscriptionService.java:733-765, 684-707).
8. A 2-second idle timer (`STREAMING_SESSION_TIMEOUT_MS`) terminates a stream without speech; every send interrupts the timer to reset it (GoogleCloudTranscriptionService.java:174, 709-714, 764). The timer thread re-arms by recursion, one stack frame per reset (GoogleCloudTranscriptionService.java:1115-1130).
9. Cost accounting: chunk durations sum into a `GoogleCloudCostLogger`; on stream end the total rounds up to whole 60-second intervals, increments `total_transcriber_g_minutes`, and the per-request counter feeds `total_transcriber_g_requests` (GoogleCloudTranscriptionService.java:508-596).
10. Response handling (GoogleCloudTranscriptionService.java:900-971): an API error message is expected noise (60 s without speech, muted mic) and terminates the stream; empty results and empty alternatives count `no_result_errors` and terminate; a final result is delivered and terminates the stream; an interim result is delivered only when its stability exceeds 0.8.
11. Result delivery dedups: an unchanged transcript is dropped unless final and non-empty (GoogleCloudTranscriptionService.java:991-1004). Each stream observer stamps all its results with one message UUID and one timestamp taken at stream start (GoogleCloudTranscriptionService.java:864-898). Results carry `interim = !isFinal`, the stability value, and the alternative's confidence (GoogleCloudTranscriptionService.java:1006-1016).
12. `onError` with `ResourceExhausted` fails all listeners with `RESOURCES_EXHAUSTED` and stops the manager permanently; other errors just recycle the stream (GoogleCloudTranscriptionService.java:1021-1038). `onCompleted` notifies listeners of completion (GoogleCloudTranscriptionService.java:1041-1048).
13. Error accounting is coarse: every API error message and every send failure increments `total_transcriber_send_errors` (GoogleCloudTranscriptionService.java:905-907, 1021-1025).

## Rust design

A `GoogleSttSession` actor per participant replaces the session plus manager plus two threads (facts 6-8): it owns a `tonic` bidi stream to the Speech-to-Text `StreamingRecognize` RPC, the cost accumulator, and the listeners. The 60-second chaining of fact 7 becomes a state field `stream_deadline` checked per chunk; the 2-second idle timer becomes one `tokio::time::sleep_until` handle reset per send, replacing the recursive thread (fact 8). Credentials map to `gcloud-sdk` application-default lookup, keeping fact 3's probe semantics.

Results map to the `TranscriptionResult` record's type; keep facts 10-12 exact: stability 0.8 gate, dedup rule, per-stream UUID/timestamp stamping, and `RESOURCES_EXHAUSTED` as the only fatal failure. Fact 4's speech-context bug must be replicated as a no-op (or an explicit disabled flag) so recognition behavior does not silently change; a fixed implementation is a behavior change against stock jigasi. Stats hooks of facts 9, 13 call the `Statistics` record's registry.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Actor task with `sleep_until` timer instead of per-send thread interrupts | Removes one interrupt plus stack frame per audio chunk | low | Checklist item 3: upstream interrupts the timer thread on every chunk, growing its stack per frame (fact 8); a deadline swap is O(1) |
| Reuse one `SpeechClient` across sessions | Saves channel setup per participant session | low | Checklist item 4: upstream builds a client per session (fact 6); gRPC channels are poolable and the API is stateless across streams |

Checklist (docs/10#5): 1. allocations: one protobuf message per audio chunk upstream; `tonic` reuses buffers per stream in the port. 2. copies: audio bytes copy once into the request; irreducible across the gRPC boundary. 3. locks: the observer lock of fact 6 collapses into the actor. 4. syscalls: one gRPC stream per 60 s window per participant, already minimal. 5. at 10x: 10x participants means 10x concurrent streams; the per-session executors (fact 6) become per-session tasks, one OS thread per participant upstream versus tasks in the port, which is the first thing that breaks. 6. techniques: none from docs/10 sections 2-4; this is a cloud-API client, not a media path.

## Tests and fixtures

Reason tests_to_port is empty: no upstream test targets this class. Required fixture (`google-stt/`, risk gate): recorded `StreamingRecognizeResponse` sequences covering interim above and below 0.8 stability, final, error-message, empty-results, and `ResourceExhausted` (facts 10-12), plus one 60-second chaining trace (fact 7). Port-level tests: stream chaining at the cost boundary (fact 7, fact 9), idle timeout termination and reset (fact 8), dedup rule (fact 11), stability gate (fact 10), language table rejection (fact 1), speech-context no-op parity (fact 4).

## Open questions

1. The exact protobuf `toString()` output of fact 5 feeds the single-request consumer; whether any deployment uses `sendSingleRequest` at all is `unverified`. If unused, the port can stub it with a warning. blocked: needs live capture or deployment survey — not statically answerable
2. `latest_long` behavior versus other models affects interim stability distribution, not the protocol; no port impact expected, note only. blocked: not answerable from the corpus; needs port-time verification
3. Whether `message.hasError()` payloads carry retryable details upstream relies on (`ResourceExhausted` arrives as `onError`, not as a message) is `unverified`; a captured failing stream would pin the mapping. blocked: needs live capture or deployment survey — not statically answerable

## 