---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java
lang: java
loc: 63
kind: source
priority: 1
target: protocol
subsystem: protocol.presence
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jitsi_participant_translation_language@jabber:client"]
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

The `jitsi_participant_translation_language` presence element: the target language into which a participant wants live translation (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java:20-30). Namespace `jabber:client`; value is element text.

## In the system

Clients set it from the subtitles UI (`translation_language` participant property, jitsi-meet:react/features/subtitles/middleware.ts:54), published through the generic `jitsi_participant_` presence path (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:1185-1187). jigasi's transcriber reads it beside the transcription language (jigasi:src/main/java/org/jitsi/jigasi/transcription/Transcriber.java:341-344). jicofo's translation wiring consumes the aggregated language requests (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2638-2767 and the translation manager).

## Behavior notes

1. Value is text content via the base-class text slot (:59-62, org.jitsi.xmpp.extensions.AbstractPacketExtension.java:470-485).
2. No language-code validation; any text round-trips. Absence means no translation request (unverified consumer default).
3. Wire rules are the shared base-class ones: escaped text, empty element when null (AbstractPacketExtension.java:179-214).

## Rust design

Share the text-extension family in `crates/protocol` (same shape as TranscriptionLanguageExtension). Consumers in `crates/sip` and `crates/focus` treat it as an opaque language tag; no normalization here.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one short text node per presence update; rare changes. |

## Tests and fixtures

No upstream test. Shared fixture `analysis/fixtures/xmpp/presence-transcription.xml` includes one presence carrying the translation language. Round-trip (R-pr-002).

## Open questions

none.
