---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterEventHandler.kt
lang: kt
kind: source
loc: 49
priority: 1
target: bridge
subsystem: control.export
status: done
decision: port
risk: low
requirements: [R-mx-009]
touchpoints: ["mediajson", "connect@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["mediajson/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
---

## Purpose

The interface between the exporter subsystem and the conference. It declares three event sinks for what an exporter peer sends back (transcription results, translated-audio media events, and talk start/stop brackets) and two SSRC lookups the exporter needs to filter and annotate outbound audio.

## In the system

`Conference` implements it as the inner `ExporterEventHandlerImpl` and passes it into `ExporterWrapper` at construction (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:336, 1683-1884). The interface exists so the exporter subsystem does not depend on `Conference` and tests can drive it with a fake (ExporterEventHandler.kt:21-26). `ExporterTest` does exactly that.

## Behavior notes

1. `handleTranscriptionResult` receives a parsed `TranscriptionResultEvent`. The conference implementation wraps it in an `EndpointMessage` with `from = "transcriber"` and broadcasts it to endpoints (ExporterEventHandler.kt:28-29; Conference.java:1696-1712).
2. `handleMediaEvent` receives translated audio as a `MediaEvent` (ExporterEventHandler.kt:31-32; Conference.java:1719).
3. `handleSendingChange(sourceName, sending, timestamp)` carries the talk boundary as an RTP timestamp at 48 kHz; for `stop` the timestamp is one past the end of the run (ExporterEventHandler.kt:34-42). The conference implementation drops unknown synthetic sources and then broadcasts the change (Conference.java:1818-1827).
4. `getAudioSourceName(ssrc)` resolves an audio SSRC to its source name for the `wants` filter; null means not signaled, so not exported (ExporterEventHandler.kt:44-45; Exporter.kt:188-193; Conference.java:1864-1879).
5. `getDiarize(ssrc)` resolves whether the SSRC's endpoint requested diarization, the colibri2 `diarize` attribute, for the serializer's event annotation (ExporterEventHandler.kt:47-48; Conference.java:1881-1884).

## Rust design

A `ExporterEventHandler` trait with the five methods, `Send + Sync`, implemented by the conference actor and handed to exporters as an `Arc`. The two SSRC lookups should take a fast path through the conference's SSRC-to-endpoint index (same index the `SsrcCache` port needs; see [[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]] open question on a prebuilt index). Event-sink calls become messages to the conference actor instead of direct calls, which removes upstream's cross-thread locking concerns.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Interface declaration only; costs live in the implementations and in Exporter.kt (docs/10-performance-playbook.md#5) |

## Tests and fixtures

No upstream test targets the interface itself; `ExporterTest` uses a fake implementation, which the port reproduces as a test double. The `mediajson/` fixtures listed in the Exporter record drive the event shapes. `decision: port` with `tests_to_port` empty per docs/11 section 3.1 rule 2: a trait with five methods, covered through the Exporter tests.

## Open questions

- None.
