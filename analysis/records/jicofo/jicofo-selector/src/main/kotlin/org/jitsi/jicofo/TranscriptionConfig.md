---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt
lang: kt
loc: 106
kind: source
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: []
rust_crates: [config, serde]
perf_items: 0
tests_to_port: ["jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt]]"
---
## Purpose

Configuration for the transcription websocket endpoint: its URL template, static HTTP headers, and ping keepalive settings, plus the merge of per-room transcription metadata over the static headers (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt:28-106).

## In the system

Singleton `TranscriptionConfig.config` (TranscriptionConfig.kt:71-72). Consumers: `JitsiMeetConferenceImpl` (transcriber connect setup) and `ColibriV2SessionManager` (connect construction). Room metadata supplies per-room `Transcription` objects (headers and URL params) through `RoomMetadataHandler`.

## Behavior notes

1. `url-template` is optional; if set and it lacks the `{{MEETING_ID}}` placeholder, a warning logs once at load (TranscriptionConfig.kt:31-38).
2. `http-headers` is an optional HOCON object flattened to a `Map<String, String>`; the getter defaults to an empty map (TranscriptionConfig.kt:40-50).
3. Ping keepalive is three keys: `ping.enabled`, `ping.interval`, `ping.timeout` (TranscriptionConfig.kt:52-62).
4. `getUrl(meetingId)` builds a `TemplatedUrl` requiring a `REGION` key and filling `MEETING_ID`; null when no template is configured (TranscriptionConfig.kt:64-68, 74-75).
5. `processTranscriptionMetadata` returns `(null, null)` when the room metadata has no transcription object; otherwise it merges custom headers over base headers (custom wins) and passes URL params through (TranscriptionConfig.kt:86-104).

## Rust design

A `TranscriptionConfig` struct parsed once at startup with the `config` crate: `Option<String>` template, `HashMap<String, String>` headers, ping triple of `bool`/`Duration`/`Duration`. `getUrl` becomes a small `TemplatedUrl` replacement (string replace of `{{MEETING_ID}}`/`{{REGION}}` placeholders). The metadata merge becomes a pure function taking `Option<RoomMetadataTranscription>`. Config keys keep their exact names.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Config reads happen once at startup; the merge runs once per transcriber connect (docs/10-performance-playbook.md#5 item 1). |

## Tests and fixtures

Port `jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt`: template warning, header merge precedence, null-metadata behavior. No fixtures.

## Open questions

none
