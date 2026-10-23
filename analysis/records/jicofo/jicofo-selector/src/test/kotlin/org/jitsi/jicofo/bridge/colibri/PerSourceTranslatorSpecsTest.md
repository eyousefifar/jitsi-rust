---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt
lang: kt
loc: 101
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
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]"

---
## Purpose

Spec for chunking translation requests into per-source translator connects under a per-connect language limit.

## In the system

Tests `perSourceTranslatorSpecs` which sits between room-metadata translation requests and `ConnectSpec` creation.

## Behavior notes

1. Within the limit, one connect per sender: id `translator-<source>-0`, type TRANSLATOR, exports the sender source, requests its language outputs (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt:30-41).
2. Over the limit, languages chunk into ceil(n/max) connects with stable `-N` id suffixes; each chunk re-exports the same source (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt:43-61).
3. Ping, when set, goes on every chunk; default is null (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt:63-88).
4. A sender with no requested languages produces no connects (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt:90-99).

## Rust design

Port as a pure function `fn per_source_translator_specs(request, url, max_languages, headers, ping) -> Vec<ConnectSpec>` in `crates/focus`; chunking is `slices::chunks(max)`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: 7 languages / max 3 -> ids -0,-1,-2 with chunks 3/3/1 (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/PerSourceTranslatorSpecsTest.kt:44-60).

## Open questions

none.
