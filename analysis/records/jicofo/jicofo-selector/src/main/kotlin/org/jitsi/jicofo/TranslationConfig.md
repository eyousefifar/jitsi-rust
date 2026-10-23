---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt
lang: kt
loc: 127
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
tests_to_port: ["jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt]]"
---
## Purpose

Configuration for live audio translation: the translator websocket URL template, static HTTP headers (e.g. service-token credentials), placement mode, per-connect language limit, and ping keepalive (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt:28-99).

## In the system

Singleton `TranslationConfig.config` (TranslationConfig.kt:102-103). Consumers: `ConferenceTranslationManager` (speech-to-speech placement), `JitsiMeetConferenceImpl` (room-metadata merge at join), `ColibriSessionManager`/`ColibriV2SessionManager` (connect construction).

## Behavior notes

1. `enabled` is true exactly when a URL template is configured; the template is checked for the `{{MEETING_ID}}` placeholder with a one-time warning (TranslationConfig.kt:32-39, 55-56).
2. `mode` parses `jicofo.translation.mode` case-insensitively, mapping `-` to `_`: `PER_SOURCE` (each sender's audio translated on its own local bridge, split by language count) or `SINGLE_BRIDGE` (one connect on one bridge handles everything) (TranslationConfig.kt:59-63, 92-99).
3. `maxLanguagesPerConnect` caps target languages per connect and applies only in `PER_SOURCE` (TranslationConfig.kt:66-71).
4. Ping keepalive keys mirror the transcription config (TranslationConfig.kt:74-84).
5. `getUrl(meetingId)` builds a `TemplatedUrl` requiring `REGION` and filling `MEETING_ID` (TranslationConfig.kt:86-90, 105-106).
6. `processTranslationMetadata` returns null when the room metadata has no custom headers, so callers fall back to the static config headers; otherwise per-room headers win (TranslationConfig.kt:119-125).

## Rust design

A `TranslationConfig` serde struct loaded once: `Option<String>` template, headers map, `Mode` enum (`PerSource`/`SingleBridge`, parsed from kebab-case), language cap, ping triple. The placement decision that consumes `Mode` lives in `ColibriV2SessionManager`/`ConferenceTranslationManager` — this file only carries the values. Keep config key names and the kebab-case parsing rule for wire/config compatibility.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Read once at startup and per room-metadata delivery; not on any message path (docs/10-performance-playbook.md#5 item 1). |

## Tests and fixtures

Port `jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt`: mode parsing, header merge precedence and null fallback, template handling. No fixtures.

## Open questions

none
