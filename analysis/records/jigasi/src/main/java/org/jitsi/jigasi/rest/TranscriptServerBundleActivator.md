---
id: jigasi:src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java
repo: jigasi
path: src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java
lang: java
loc: 68
kind: source
priority: 1
target: sip
subsystem: sip.rest
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [axum, tower-http]
perf_items: 0
tests_to_port: []
fixtures_needed: ["sip/transcripts/"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/Main.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/LocalJsonTranscriptHandler.java]]"
---
## Purpose

`TranscriptServerBundleActivator` starts a second Jetty server that serves finished transcription files as static content. It is the HTTP file host for `LocalTxtTranscriptHandler` and `LocalJsonTranscriptHandler` output (jigasi:src/main/java/org/jitsi/jigasi/rest/TranscriptServerBundleActivator.java:26-31, 56-67).

## In the system

`Main` wires it after `RESTBundleActivator` (jigasi:src/main/java/org/jitsi/jigasi/Main.java:337). It overrides `initializeHandlerList` (not the servlet-context hook), so its file handler runs before the shared servlet context in the base class's handler sequence (jigasi:src/main/java/org/jitsi/jigasi/rest/AbstractJettyBundleActivator.java:304-315). The served root comes from `AbstractTranscriptPublisher.getLogDirPath`.

## Behavior notes

1. Config prefix `org.jitsi.jigasi.transcription` (TranscriptServerBundleActivator.java:40-51).
2. Directory listing is disabled; the handler serves only files under the transcript root (TranscriptServerBundleActivator.java:62).
3. The root is `org.jitsi.jigasi.transcription.DIRECTORY`, default `/var/lib/jigasi/transcripts` (TranscriptServerBundleActivator.java:63-64; jigasi:src/main/java/org/jitsi/jigasi/transcription/AbstractTranscriptPublisher.java:48-52, 115-117, 258-263).
4. Because it uses `initializeHandlerList`, this server also serves `/metrics` (base class registers it inside the servlet context) (AbstractJettyBundleActivator.java:299-315).

## Rust design

A second axum listener in the `sip` crate's startup with a `tower-http` `ServeDir` route: `dir_listing(false)`, root from the config key of fact 3 kept verbatim. Decision `port` (the static-file behavior is user-visible; focus participants receive transcript links pointing at this server). The port is ~15 lines; the whole record's value is the config contract and the mount order (facts 1-4). Same port-gate and TLS behavior as the base record.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Static file serving with sendfile-style IO in tower-http. Checklist (docs/10#5): transcript fetches are rare, human-triggered, and not on any call path. |

## Tests and fixtures

No upstream test. Fixture `sip/transcripts/`: one small txt and one json transcript in the default layout, to test fetch paths and the no-listing rule (fact 2). Port-level test: fetching a file under the root works, fetching `/` or a directory path does not list.

## Open questions

1. Transcript file names and the per-conference subdirectory layout are decided by `AbstractTranscriptPublisher` and the handler records, not here (`unverified` in this record). Confirm with the `transcription/` wave records. blocked: port design decision (record the choice at implementation time)

## 