---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java
lang: java
loc: 64
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jitsi_participant_transcription_language@jabber:client"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/presence-transcription.xml"]
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

The `jitsi_participant_transcription_language` presence element: the source language a participant wants transcribed (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java:20-30). Namespace `jabber:client`; value is element text.

## In the system

Clients set the matching local participant property (`transcription_language`, lib-jitsi-meet:JitsiConference.ts:4671), which lib-jitsi-meet publishes as a `jitsi_participant_`-prefixed presence node (generic path, lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1185-1187). jigasi's transcriber reads the extension per presence update (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:338-341). The jicofo conference core owns the transcription wiring these language updates feed (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2638-2767, transcription enable and per-member sessions).

## Behavior notes

1. Value is text content via the `AbstractPacketExtension` text slot (:60-63, base class org.jitsi.xmpp.extensions.AbstractPacketExtension.java:470-485).
2. There is no language validation; any text round-trips. Absence means "no explicit source language" (unverified: consumers treat null as default).
3. Parsing and serialization follow the base class rules: text escaped on write, empty element when text is null (AbstractPacketExtension.java:179-214).

## Rust design

Share the text-extension family in `crates/protocol` (one struct or enum variant `TranscriptionLanguage(String)`). The `crates/sip` transcription gateway consumes it; the value forwards to the transcriber unchanged, so no normalization here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one short text node per presence update; language changes are rare. |

## Tests and fixtures

No upstream test. Fixture `analysis/fixtures/xmpp/presence-transcription.xml` (shared with the request, status, and translation records): one presence carrying the language element, one without. Round-trip (R-pr-002).

## Open questions

none.
