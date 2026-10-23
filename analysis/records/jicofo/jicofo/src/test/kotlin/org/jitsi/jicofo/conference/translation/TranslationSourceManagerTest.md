---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt
lang: kt
loc: 140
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt]]"

---
## Purpose

Spec for minting stable synthetic SSRC sources per (sender, language) for live translation.

## In the system

Tests [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt]] `update` with a deterministic SSRC generator.

## Behavior notes

1. One synthetic audio source named `<base>.<lang>` per requested language, marked synthetic, with a minted SSRC (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt:39-55).
2. SSRCs are stable across identical updates; adding a language mints only the new one; dropping a language removes its source (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt:70-91).
3. The generator skips SSRCs already in use in the conference (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt:93-99).
4. Senders without a resolvable base source name are skipped (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt:101-111).

## Rust design

Port as a map `(sender, lang) -> Source` with an injected SSRC allocator closure in `crates/focus`; output feeds `per_source_translator_specs`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
