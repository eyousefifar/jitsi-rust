---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt
lang: kt
loc: 153
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: medium
requirements: [R-fc-008]
touchpoints: ["json-message@http://jitsi.org/jitmeet"]
rust_crates: [serde, serde_json]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt"]
fixtures_needed: ["xmpp/json-message.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriSessionTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt]]"
---
## Purpose

The typed JSON payloads the focus consumes from the `json-message` envelope and the MUC config form: AV moderation commands and room metadata (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt:31-48, 64-67).

## In the system

`JsonMessage.parse` is the only entry point. `AvModerationHandler` parses incoming moderation commands (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt:67) and `RoomMetadataHandler` parses room metadata from the MUC config form (RoomMetadataHandler.kt:53). The envelope itself is `JsonMessageExtension` (`json-message`, namespace `http://jitsi.org/jitmeet`, record exists). `JingleSession` writes a different JSON shape (`{"sources":...}`) directly into the same envelope and does not use this class (jingle/JingleSession.kt:406-411).

## Behavior notes

1. Polymorphic parse on the `"type"` field: `av_moderation` and `room_metadata` (jicofo:.../JsonMessage.kt:31-37, 60, 151).
2. The shared mapper enables case-insensitive enums and strict duplicate detection, so a duplicated JSON key fails the parse (jicofo:.../JsonMessage.kt:39-42).
3. All fields are optional; unknown fields are ignored (`@JsonIgnoreProperties` on every class) (jicofo:.../JsonMessage.kt:36, 50, 68).
4. `AvModerationMessage` carries room, enabled, mediaType, actor, and per-media-type whitelists (jicofo:.../JsonMessage.kt:51-57).
5. `RoomMetadata.Metadata` carries visitors, startMuted, moderators, participants, recording, asyncTranscription, participantsSoftLimit, visitorsEnabled, lobbyEnabled, transcription, translation, audioTranslationRequests, and recordingParams (jicofo:.../JsonMessage.kt:71-95).
6. `Visitors.transcribingLanguages` is aggregated across visitor nodes by mod_visitors_component; each visitor node's presence is not visible to the focus (jicofo:.../JsonMessage.kt:99-109).
7. `Transcription` and `Translation` redact `urlParams` and `httpHeaders` in `toString`, so secrets never hit logs (jicofo:.../JsonMessage.kt:138-139, 146).
8. `recordingParams` (admin-only desired recording shape) is a separate field from `recording` (client-visible state) so the admin path cannot overwrite the client view (jicofo:.../JsonMessage.kt:89-94).

## Rust design

`serde` untagged-by-tag enum: `#[serde(tag = "type", rename_all = "snake_case")] enum JsonMessage { #[serde(rename = "av_moderation")] AvModeration(...), #[serde(rename = "room_metadata")] RoomMetadata(...) }` with `#[serde(deny_duplicate_fields)]`-equivalent handling (serde_json lacks strict duplicate detection; add a pre-pass with `serde_json::Map` checks or accept and document the difference — upstream fails on duplicates, so port a small duplicate-key detector using a custom `Deserialize` seed or parse with `serde_path_to_error` plus a duplicate guard). Keep field names exactly as the JSON keys with `#[serde(rename_all = "camelCase")]`. Implement `Display`/`Debug` for the transcription and translation structs with the redaction of fact 7.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One parse per MUC config form or moderation command. Control-plane frequency only (docs/10 checklist item 1: not a data path).

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt`; it covers both subtypes, unknown fields, and the duplicate-key failure (JsonMessageTest.kt:27-183). Fixture `xmpp/json-message.xml` (already named by the envelope record) plus the raw JSON bodies from that test as `json/av_moderation.json` and `json/room_metadata.json`. Risk: medium because schema drift against the prosody module silently drops fields; the fixture set pins the current shape.

## Open questions

1. serde cannot express Jackson's `STRICT_DUPLICATE_DETECTION` directly. Resolve by porting the duplicate-key check from the test expectations; confirm the exact failure mode (exception text is irrelevant, only the failure matters). resolved: failure mode settled: the port fails the parse on duplicate JSON keys; only the failure matters (the test pins it), matching Jackson's STRICT_DUPLICATE_DETECTION
