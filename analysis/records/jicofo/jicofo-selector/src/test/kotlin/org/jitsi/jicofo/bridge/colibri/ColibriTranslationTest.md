---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt
lang: kt
loc: 217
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

Colibri2 wire spec for live translation: translator connects as create/update/expire deltas on the sender's bridge.

## In the system

Drives `ColibriV2SessionManager.setTranslator` against the [[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt]] fake and captures `ConferenceModifyIQ` requests.

## Behavior notes

1. Enabling translation sends a `translator-<source>-0` connect with create=true, type TRANSLATOR, exporting the sender source and requesting its language outputs (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:122-146).
2. The connect URL resolves the `{{REGION}}` template to the bridge region (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:143-145).
3. A language change re-signals the same connect id as an update (create=false) (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:148-166); disabling expires it (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:168-181).
4. Per-room headers override config headers on the connect; with none configured the connect carries no headers (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:183-215).

## Rust design

Port as session-manager translator state: per-source connect map, diff against previous specs, emit create/update/expire on the next `ConferenceModify`. Wire elements are colibri2 `Connect` from `crates/protocol` (`colibri2` namespace, docs/04).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: connect ids `translator-p1-a0-0`, exports `[p1-a0]`, requests `[p1-a0.en, p1-a0.es]`, templated URL `wss://{{REGION}}.translate.example.com/t` -> `wss://us-east.translate.example.com/t` (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt:114-145).

## Open questions

none.
