---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt
lang: kt
loc: 257
kind: test
priority: 2
target: focus
subsystem: focus.config
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"

---
## Purpose

Config spec for `jicofo.transcription.*`: HTTP headers, templated URL, room-metadata overrides, and ping settings.

## In the system

Acceptance check for [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt]]. Metadata types come from the room-metadata JSON ([[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt]]).

## Behavior notes

1. `jicofo.transcription.http-headers` defaults to empty and accepts arbitrary header maps (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:28-77).
2. `url-template` supports `{{REGION}}`/`{{MEETING_ID}}` substitution; `getUrl(...).resolve("REGION", ...)` produces the final URL (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:80-106).
3. `processTranscriptionMetadata`: null/empty metadata yields nulls (fall back to config); room-supplied headers merge over config headers with custom precedence; urlParams pass through separately (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:109-168).
4. Ping config: enabled flag, interval, timeout with seconds or milliseconds units (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:171-221), combinable with URL and headers (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:223-254).

## Rust design

Port into `crates/focus` config: a `TemplatedUrl` type with required-key substitution, header merge helper `fn process_transcription_metadata(meta, base) -> (Option<Headers>, Option<Params>)`, and ping settings as `Duration`s.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the HOCON blocks above, esp. `wss://{{REGION}}.example.com/recorder/{{MEETING_ID}}` resolving to `wss://us-west.example.com/recorder/test-meeting-123` (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt:96-98).

## Open questions

none.
