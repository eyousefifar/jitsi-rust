---
id: jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGateway.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/TranscriptionGateway.java
lang: java
loc: 287
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: medium
requirements: [R-fc-006]
touchpoints: ["rayo@xmpp:jitsi.org:protocol/rayo", "json-message@http://jitsi.org/protocol/jitsi-meet"]
rust_crates: [tokio, reqwest, tracing, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: ["transcription/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/AbstractGateway.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/CallContext.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/Util.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/action/ActionServicesHandler.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControl.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/xmpp/CallControlMucActivator.java]]"
---
## Purpose

`TranscriptionGateway` creates `TranscriptionGatewaySession`s for conferences whose audio gets transcribed. Its one interesting job is transcriber selection per call: query a remote config URL (with optional ASAP JWT auth), fall back to the local `customService` property, else default to Google Cloud (TranscriptionGateway.java:142-177, 244-277).

## In the system

`JigasiBundleActivator` constructs it when transcription is enabled and registers it as an OSGi service (JigasiBundleActivator.java:271-287). `CallControl.handleDialIQ` selects it exactly like `SipGateway` (CallControl.java:234). The session gets the chosen `AbstractTranscriptionService`, the shared `TranscriptHandler`, and the `ActionServicesHandler` (267-274); `stop()` only stops the action handler (131-140).

## Behavior notes

1. Transcriber registry is a static name-to-class map: `GOOGLE`, `ORACLE_CLOUD_AI_SPEECH`, `EGHT_WHISPER`, `VOSK` (TranscriptionGateway.java:103-108).
2. Remote selection issues a blocking `HttpURLConnection` GET to `remoteTranscriptionConfigUrl?conferenceFullName=<url-encoded room jid>` with a 3 s connect timeout, optional ASAP bearer token from a PEM private key file (kid + audience properties), and reads `transcriberType` from the JSON body (156-242). Any failure returns null and falls through.
3. Local fallback reads `org.jitsi.jigasi.transcription.customService` as a class name; a class that fails to instantiate logs a warning and falls back to `GoogleCloudTranscriptionService` (169-174, 249-265).
4. Selection runs per `createOutgoingCall`, on the caller's thread, before the session exists (245-247).
5. `isReady()` is hard-coded true; there is no registration state to wait for (283-286).
6. The ASAP token is regenerated per request from the PEM file on disk (193-208); key contents are Base64-encoded into `Util.generateAsapToken` (200-202).

## Rust design

The gateway instance of the `Gateway` trait (see `AbstractGateway` record). Transcriber selection becomes an enum `TranscriberKind { Google, Oracle, WhisperEght, Vosk, Custom(String) }` resolved by an async `select_transcriber(ctx)`: `reqwest` GET with 3 s connect timeout replaces the blocking call (fact 2); the ASAP token comes from a cached key pair loaded once, refreshed on file mtime change, since regenerating a signed JWT per call (fact 6) buys nothing. Reflection (fact 3) collapses into the enum — the `customService` property names one of the built-ins, and an unknown name logs and falls back to Google. `is_ready() == true` stays (fact 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the ASAP signing key and reuse tokens within their validity | Removes a file read and one RSA/EC sign per dial | low | Checklist item 5 at 10x: every dial-in transcription request re-reads and re-signs (fact 6); a dial storm multiplies signing work for identical audience |

Checklist (docs/10#5): 1. allocations: one HTTP round trip and JSON parse per dial, not per message. 2. copies: the response is accumulated line-by-line into a StringBuilder (216-220), replaced by one buffered read. 3. locks: none. 4. syscalls: the blocking GET parks a thread for up to 3 s (fact 4); async removes the park. 5. at 10x: the synchronous selection on the dial path (fact 4) is the first bottleneck. 6. technique: async HTTP (docs/09#3.2). No media passes through this file; audio flows in the session record.

## Tests and fixtures

No upstream test touches this gateway: `CallsHandlingTest` only notes its absence (jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java:463) and no transcription test exists in this tree. `decision: port` reason: the selection logic (facts 2-3) is the only stateful behavior and is fully testable at port level. Port-level tests: remote selection happy path, non-200 fallthrough to the config property, unknown `transcriberType` falls back to Google. Fixtures: `transcription/` with a remote-config JSON response and a sample PEM key for the ASAP header.

## Open questions

1. The remote config contract (`transcriberType` values beyond the four static names) is deployment-specific and `unverified`; confirm from the deployment's config service before M7. blocked: needs live capture or deployment survey — not statically answerable

## 