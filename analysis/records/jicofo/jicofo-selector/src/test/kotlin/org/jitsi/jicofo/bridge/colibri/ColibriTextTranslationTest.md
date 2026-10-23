---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt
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

Colibri2 wire spec for text-translation language requests riding on the transcriber connect.

## In the system

Companion to the transcription spec: `setTextTranslationLanguages` updates the requests on the existing `transcriber` connect.

## Behavior notes

1. Requesting languages after the transcriber connect exists updates it in place; id and url stay stable (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt:123-143).
2. Languages requested before the connect exists are applied at creation (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt:145-158).
3. Re-requesting the same set, in any order, signals nothing (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt:173-188).
4. Giving up the last language signals an empty requests list, which stops translation (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt:190-204).
5. Languages with no transcriber at all signal nothing (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt:206-216).

## Rust design

Port as language-set diffing on the transcriber connect in `crates/focus`; order-insensitive comparison matches `ConnectSpec.sameAs`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
