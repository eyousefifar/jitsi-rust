---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java
lang: java
loc: 26
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-008]
touchpoints: ["<mute> (http://jitsi.org/jitmeet/audio)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
---

## Purpose

Three-value enum for the outcome of a mute or unmute request: `SUCCESS`, `NOT_ALLOWED`, `ERROR` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java:20-26).

## In the system

Produced only by `JitsiMeetConferenceImpl.handleMuteRequest` (JitsiMeetConferenceImpl.java:1670-1739), whose contract fixes the meaning of each value (JitsiMeetConference.java:142-151). Consumed by `MuteIqHandler`, which maps the value to the IQ result or error ([jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]).

## Behavior notes

1. Value semantics per the interface contract: `NOT_ALLOWED` when the muter lacks permission, `ERROR` when the bridge operation failed, `SUCCESS` otherwise (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java:142-151).
2. The three values are wire-visible: `MuteIqHandler` maps `SUCCESS` to an IQ result, `NOT_ALLOWED` to a `not-allowed` error, and `ERROR` to `internal-server-error` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt:130-155).

## Rust design

`enum MuteResult { Success, NotAllowed, Error }` in `crates/focus::conference`, returned by the conference actor's mute message. Keep the three-value shape; do not merge `NotAllowed` into a generic error, because clients render the two differently.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A three-value enum; no runtime cost. |

## Tests and fixtures

No dedicated upstream test. The mute paths are covered by the conference suites listed in the Impl record. No fixtures beyond the mute IQ pairs already listed there.

## Open questions

none
