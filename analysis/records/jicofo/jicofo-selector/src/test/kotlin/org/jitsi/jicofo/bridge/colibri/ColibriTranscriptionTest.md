---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt
lang: kt
loc: 243
kind: test
priority: 2
target: focus
subsystem: control.topology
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt]]"

---
## Purpose

Colibri2 wire spec for transcription: a single `transcriber` connect, its URL params/headers, and the per-endpoint diarize flag.

## In the system

Drives `ColibriV2SessionManager` transcription configuration before and after the bridge session exists.

## Behavior notes

1. Configuring transcription before session creation puts the Connect in the conference-create request, with custom HTTP headers and URL params appended to the transcriber URL (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt:125-151).
2. Configuring after creation signals a `setTranscriberUrl` update with the same header/param handling (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt:153-179).
3. `diarize=true` on a participant sets the diarize attribute on its colibri2 endpoint; false omits it (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt:181-205).
4. Without custom headers or params the connect uses the base URL with no query and no headers (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt:207-243).

## Rust design

Port as the transcription branch of the session manager: `set_transcriber(url, headers, params)` diffs into connects; diarize rides on endpoint allocation parameters.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: connect id `transcriber`; URL param appending; diarize attribute presence/absence (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt:137-205).

## Open questions

none.
