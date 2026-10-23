---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt
lang: kt
loc: 385
kind: test
priority: 2
target: focus
subsystem: control.client-protocol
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranscriptionConfigTest.kt]]"

---
## Purpose

Acceptance spec for `JsonMessage.parse`: the JSON messages clients send through MUC (`room_metadata`, `av_moderation`).

## In the system

Pins the wire JSON dialect handled by [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]. The embedded JSON strings are the port vectors.

## Behavior notes

1. `type: room_metadata` parses visitors.live and ignores unknown fields (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:31-49).
2. Metadata accepts moderators, participants, and partial startMuted (audio only) (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:68-109).
3. audioTranslationRequests maps endpoint IDs to language lists (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:111-132).
4. recordingParams is optional per-field: absent fields stay null so Jibri keeps its own defaults (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:133-190).
5. Visitor transcribing languages is a comma-joined string with a count; empty string means none left (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:202-246), and older senders omit both fields (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:247-260).
6. Missing `type` or invalid JSON throws (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:262-277).
7. `av_moderation` parses minimal and full forms; mediaType and whitelist keys are case-insensitive (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:280-365); an unknown media type throws (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/JsonMessageTest.kt:368-383).

## Rust design

Port as serde structs with `#[serde(default)]` option fields and case-insensitive enum deserializers in `crates/focus`. Keep unknown-field tolerance with `deny_unknown_fields` OFF.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. The inline JSON strings are the vectors; port them verbatim as Rust `const` JSON test data. Covers the docs/04 client JSON messages for room metadata and A/V moderation.

## Open questions

none.
