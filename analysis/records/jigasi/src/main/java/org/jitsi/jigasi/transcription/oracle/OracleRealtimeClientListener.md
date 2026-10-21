---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClientListener.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClientListener.java
lang: java
loc: 35
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: ["oracle-realtime-ws"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/oracle-ws/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
---

## Purpose

`OracleRealtimeClientListener` is the six-method callback interface for OCI websocket events: `onClose`, `onAckMessage`, `onResult`, `onError`, `onConnect`, `onConnectMessage`.

## In the system

`OracleRealtimeClient` invokes it from websocket callbacks; the message-type dispatch maps one reply type to one method (jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java:107, 126, 149, 171-185). `OracleTranscriptionService.OracleStreamingSession` is the only implementor (jigasi:.../transcription/OracleTranscriptionService.java:203, 323-382).

## Behavior notes

1. Six methods, no default implementations, no result value (jigasi:.../oracle/OracleRealtimeClientListener.java:22-35).
2. `onAckMessage` and `onConnectMessage` currently only log in the sole implementor; `onResult` carries the transcription; `onClose`/`onError` drive session teardown state (jigasi:.../transcription/OracleTranscriptionService.java:323-382).
3. Calls arrive on Jetty callback threads, so implementors must be thread-safe; `onClose` is additionally submitted to the client's pool (jigasi:.../oracle/OracleRealtimeClient.java:92, 159).

## Rust design

Fold into the `OracleConnection` actor design (see the `OracleRealtimeClient` record): the six methods become one `enum OracleEvent { Connected, Ack, Result(..), Error(..), Closed { code, reason } }` delivered on an mpsc channel. The implementor's per-event semantics stay in the `OracleTranscriptionService` port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Interface only; no behavior or allocations of its own |

Checklist (docs/10#5): not on a data path; nothing to answer.

## Tests and fixtures

Nothing to port. Event-to-method mapping is exercised by the `sip/oracle-ws/` fixture in the `OracleRealtimeClient` port tests.

## Open questions

none
