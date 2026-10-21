---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java
lang: java
loc: 114
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["transcription-status@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-transcription.xml"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/TranscriptEvent.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

The `transcription-status` MUC-presence element: the transcriber broadcasts whether transcription is `ON` or `OFF` to all participants (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java:20-27). Namespace `jabber:client`; one `status` attribute.

## In the system

The transcriber gateway publishes it: jigasi maps transcript events to `Status.ON`/`Status.OFF` and sets the attribute (jigasi:src/main/java/org/jitsi/jigasi/TranscriptionGatewaySession.java:762-769). Clients consume it only from a hidden-domain member with the transcriber feature and emit `TRANSCRIPTION_STATUS_CHANGED` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1147-1160). The jicofo conference core tracks the same state for its transcription wiring (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2638-2767).

## Behavior notes

1. `setStatus` writes the enum's name (`ON`/`OFF`, TranscriptionStatusExtension.java:58-61, 82-87).
2. `getStatus` uppercases the attribute and calls `Status.valueOf`; a missing or unknown attribute throws (TranscriptionStatusExtension.java:68-72). The Rust port must model this as a typed error, not a panic; the wire shape stays `ON`/`OFF` only.
3. The attribute rides the base-class map, so serialization is insertion-ordered and the value is plain text (org.jitsi.xmpp.extensions.AbstractPacketExtension.java:164-172).

## Rust design

`enum TranscriptionStatus { On, Off }` inside the presence-extension model in `crates/protocol`; `parse` returns `Result<_, ParseError>` for unknown or missing values (fact 2, strictness is a behavior fact clients rely on by never sending others).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one attribute per presence from a single transcriber member; negligible rate. |

## Tests and fixtures

No upstream test. Shared fixture `analysis/fixtures/xmpp/presence-transcription.xml`: statuses `ON` and `OFF`, plus one unknown value for the error case (fact 2). Round-trip (R-pr-002).

## Open questions

none.
