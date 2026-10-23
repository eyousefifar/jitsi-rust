---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt
lang: kt
loc: 93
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt]]"

---
## Purpose

Config spec for `jicofo.translation.*`: static HTTP headers and per-room header merge from room metadata.

## In the system

Acceptance check for [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt]].

## Behavior notes

1. `jicofo.translation.http-headers` defaults to empty (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt:27-48).
2. `processTranslationMetadata(null|empty)` returns null so callers fall back to config headers (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt:51-66).
3. Room-supplied headers merge over config headers; custom keys win on conflict (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt:69-81); empty custom headers return base unchanged (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/TranslationConfigTest.kt:83-90).

## Rust design

Port the header-merge rule alongside the transcription one; share one `merge_headers(base, custom)` helper in `crates/focus`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
