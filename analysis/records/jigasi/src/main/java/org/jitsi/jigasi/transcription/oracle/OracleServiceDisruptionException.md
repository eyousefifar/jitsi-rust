---
id: jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleServiceDisruptionException.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/transcription/oracle/OracleServiceDisruptionException.java
lang: java
loc: 29
kind: source
priority: 1
target: sip
subsystem: sip.transcription
status: done
decision: port
risk: low
requirements: []  # docs 02-07 have no transcription requirement IDs
touchpoints: ["oracle-realtime-ws"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/OracleTranscriptionService.java]]"
---

## Purpose

`OracleServiceDisruptionException` is the checked exception signaling that the OCI speech session is unusable, either at connect or on send.

## In the system

`OracleRealtimeClient.open` wraps every connect failure in it, and `sendAudioData` throws it when the session is closed (jigasi:src/main/java/org/jitsi/jigasi/transcription/oracle/OracleRealtimeClient.java:234-238, 260-263). `OracleTranscriptionService.connect` lets it propagate to `Participant`'s send path, where the surrounding catch treats it as a dropped frame (jigasi:.../transcription/OracleTranscriptionService.java:241-267; send at 287).

## Behavior notes

1. Two constructors: a message string and a wrapped cause; no other members (jigasi:.../oracle/OracleServiceDisruptionException.java:21-29).
2. It is unchecked-in-practice only because callers catch broadly; the session keeps no retry state of its own (jigasi:.../oracle/OracleRealtimeClient.java:234-238).

## Rust design

`enum OracleError { Disrupted(String), Io(..), Sign(..) }` implementing `std::error::Error` in `crates/sip/src/transcription/oracle.rs`. The message-vs-cause pair becomes variant payloads. Behavior parity: connect failure and send-on-closed-session must surface the same way to the caller that today catches this exception.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Exception type only; error paths are cold |

Checklist (docs/10#5): not on a data path; error construction is rare and off the frame path.

## Tests and fixtures

Nothing to port. Error mapping is covered by the `OracleRealtimeClient` port tests (send on closed session, failed connect).

## Open questions

none
