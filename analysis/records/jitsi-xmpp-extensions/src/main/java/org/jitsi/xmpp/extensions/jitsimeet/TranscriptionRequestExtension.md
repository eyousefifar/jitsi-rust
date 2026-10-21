---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java
lang: java
loc: 46
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jitsi_participant_requestingTranscription@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-transcription.xml"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

Marker presence element `jitsi_participant_requestingTranscription`: the sender wants a transcriber in the conference (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java:20-25). Namespace `jabber:client`. No attributes, no text.

## In the system

Clients set the flag from the subtitles UI (`requestingTranscription` participant property, jitsi-meet:react/features/subtitles/middleware.ts:48, 378), which publishes the presence node through the generic `jitsi_participant_` path (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1185-1187). jigasi's transcriber checks the marker to decide `wantsToBeTranscribed` (jigasi:src/main/java/org/jitsi/jigasi/transcription/Participant.java:402-407, 792-793). jicofo's conference core counts waiting transcription members when wiring the transcriber (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2638-2767).

## Behavior notes

1. Presence of the element is the request; there is no value (:42-45, empty element, base class org.jitsi.xmpp.extensions.AbstractPacketExtension.java:179-188).
2. Parsing and registration follow the generic extension path; no dedicated provider exists in this file.

## Rust design

A unit variant in the presence-extension enum in `crates/protocol`. The `crates/sip` transcription gateway reads it as a boolean member flag; the `crates/focus` conference core mirrors jicofo's waiting-members logic (fact line JitsiMeetConferenceImpl.java:2638-2767).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: empty marker element on presence; zero data to move. |

## Tests and fixtures

No upstream test exists for this element; that is the written reason for empty `tests_to_port`. The shared fixture `analysis/fixtures/xmpp/presence-transcription.xml` includes one presence carrying the marker; assert round-trip against it (R-pr-002).

## Open questions

none.
