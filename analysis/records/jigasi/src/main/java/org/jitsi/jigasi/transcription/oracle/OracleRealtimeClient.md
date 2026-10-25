---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java
lang: java
loc: 327
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: high
requirements: [R-si-003]
touchpoints: ["oracle-realtime-ws"]
rust_crates: [tokio, tokio-tungstenite, serde_json, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["sip/oracle-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClientListener.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleServiceDisruptionException.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
---
## Purpose

`OracleRealtimeClient` is the websocket transport for one OCI realtime speech session. It builds the transcribe-stream URL with query parameters, signs and sends the authentication message on connect, forwards binary audio, and dispatches `RealtimeMessage` replies to the `OracleRealtimeClientListener`.

## In the system

`OracleTranscriptionService.OracleStreamingSession` is the sole constructor caller and the sole `OracleRealtimeClientListener` implementor (jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java:203, 230-239; interface at oracle/OracleRealtimeClientListener.java:22-35). Its `open`, `sendAudioData`, and `close` are the session's connect/send/end path (jigasi:.../transcription/OracleTranscriptionService.java:241-314).

## Behavior notes

1. Connect URL: `<server>:<port>/ws/transcribe/stream?` plus optional query params in this order: `isAckEnabled`, `shouldIgnoreInvalidCustomizations`, `partialSilenceThresholdInMs`, `finalSilenceThresholdInMs`, `languageCode`, `modelDomain`, `customizations` (URL-encoded JSON of the customizations map); a trailing `&` is stripped (jigasi:.../oracle/OracleRealtimeClient.java:202-228).
2. The upgrade request sets header `Content-Type` to the audio encoding string from `RealtimeParameters` (jigasi:.../oracle/OracleRealtimeClient.java:230-231).
3. `open` creates a fresh `WebSocketClient` (the code's own TODO says it should be global) and awaits connect with a 10 s timeout; any failure becomes `OracleServiceDisruptionException` (jigasi:.../oracle/OracleRealtimeClient.java:202-239).
4. On open it immediately sends the credentials message: a `RealtimeMessageAuthenticationCredentials` JSON holding `compartmentId` and a header map produced by OCI's `DefaultRequestSigner` signing the destination URI as GET, plus the `uri` field (jigasi:.../oracle/OracleRealtimeClient.java:136-151, 299-319).
5. Replies are Jackson-polymorphic `RealtimeMessage`s dispatched by type: `AckAudio`, `Connect`, `Result`, `Error`; an `Error` message reaches the listener as a `ConnectException` (jigasi:.../oracle/OracleRealtimeClient.java:159-193). A malformed reply rethrows `JsonProcessingException` out of the callback (jigasi:.../oracle/OracleRealtimeClient.java:188-192).
6. `sendAudioData` throws `OracleServiceDisruptionException` when the session is null, logs and drops when `isConnected` is false, and otherwise sends the wrapped bytes under the instance monitor (jigasi:.../oracle/OracleRealtimeClient.java:258-277).
7. `close` marks the closure client-initiated, closes the session, stops the client, and clears `isConnected`; `onClose` reports `closedBy` as client or server accordingly and notifies the listener on the shared `jigasi-oracle-ws` pool (jigasi:.../oracle/OracleRealtimeClient.java:57, 89-109, 280-297).
8. `isConnected` is a plain non-volatile boolean written from Jetty callbacks and read from sender threads, so senders can act on a stale value (jigasi:.../oracle/OracleRealtimeClient.java:45, 246-249).
9. The `ObjectMapper` is configured to ignore unknown reply fields and to serialize all bean properties of the outgoing credentials message (jigasi:.../oracle/OracleRealtimeClient.java:52-55).
10. `sendMessage` is public and sends raw text with failures only logged (jigasi:.../oracle/OracleRealtimeClient.java:321-326).

## Rust design

One `OracleConnection` task pair in `crates/sip/src/transcription/oracle.rs`: a sink task owning the `tokio-tungstenite` `WebSocketStream` write half, and a reader task parsing replies with `serde_json` into `enum RealtimeMessage { AckAudio, Connect, Result(..), Error(String) }`, forwarding to the listener channel. State that upstream tracks in `isConnected`/`session` (facts 6, 8) collapses into the sink's `Option<Sender>`; "session closed" becomes a typed send error mapping to `OracleServiceDisruptionException`'s port (`OracleError::Disrupted`). URL assembly of fact 1 ports byte-for-byte (param order, encoding, trailing-`&` strip) because the server parses it — pin with the fixture. The credentials message of fact 4 needs an OCI request-signer port (SHA-256 HMAC per OCI's signing spec); the exact signed-header set is the fixture's job. The throw-out-of-callback of fact 5 becomes a logged parse error on the reader task; the session then closes, which matches upstream's effective behavior since Jetty fails the session.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Global connector instead of a fresh `WebSocketClient` per session (the upstream TODO) | Removes a thread pool and handshake setup per participant session | low | Checklist item 4 (docs/10#5): every session constructs and starts its own client (fact 3); the same trade recorded in the `OracleTranscriptionService` record applies here at the transport layer |

Checklist (docs/10#5): 1. one wrap per audio frame upstream, zero-copy; keep `Bytes` pass-through. 2. one copy (bytes into the frame), unavoidable. 3. the instance monitor per send (fact 6) leaves with the actor model. 4. one socket per session; see table. 5. at 10x speakers, sockets and signer invocations multiply; signing happens once per session. 6. no S1-S9 applies.

## Tests and fixtures

No upstream unit test. Required before the port passes (risk:high gate; this record owns the wire shapes that the `OracleTranscriptionService` record deferred): fixture `sip/oracle-ws/` — recorded session showing the upgrade URL with every query param variant (fact 1), the `Content-Type` header (fact 2), the credentials message JSON (fact 4), an ack, a connect ack, a result, an error message, and a server-initiated close (facts 5, 7). Port-level tests: URL assembly with missing optional params (fact 1), send on closed session errors (fact 6), error message becomes listener error (fact 5), close attribution (fact 7).

## Open questions

1. The exact JSON field names of `RealtimeMessageAuthenticationCredentials` and the `RealtimeMessage` type discriminator live in the OCI SDK, outside `reference/`; `unverified` until captured in the fixture. blocked: needs live capture or deployment survey — not statically answerable
2. The OCI request-signing algorithm (headers included, signing string shape) is `unverified`; resolve from the OCI SDK docs or a captured handshake, then freeze in the fixture. blocked: needs live capture or deployment survey — not statically answerable

## 