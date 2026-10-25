---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManager.kt
lang: kt
loc: 132
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [rand]
perf_items: 0
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt]]"
---
## Purpose

Pure computation layer for live translation: given the request map (sender endpoint id -> language codes), it computes one synthetic audio `Source` per `(sender, language)`, names each `<baseName>.<language>`, and mints collision-free SSRCs. It holds allocation state and performs no side effects.

## In the system

Owned by [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt], constructed at its line 44 and driven from its `apply` (ConferenceTranslationManager.kt:77). The only other consumer is its own test (jicofo/src/test/kotlin/org/jitsi/jicofo/conference/translation/TranslationSourceManagerTest.kt).

## Behavior notes

1. `TranslationSources` carries per-sender synthetic sets, request names (what the bridge asks the translator for), and export names (the real base audio sources exported to it); `isEmpty` means no senders (jicofo:.../TranslationSourceManager.kt:31-38).
2. `update` rebuilds the allocation map from the requests: senders with no languages or no resolvable base name are skipped and their synthetic sources dropped; duplicate languages dedupe (lines 67-97).
3. SSRC stability: an existing `(sender, language)` keeps its SSRC; only the name is refreshed when the base name changed, so re-application never churns SSRCs (lines 82-86).
4. New sources are `MediaType.AUDIO`, `synthetic=true`, named `<baseName>.<language>` (lines 88-94, 130).
5. `mintSsrc` retries up to 1000 times for a nonzero candidate that is unused by real conference sources, by already-allocated synthetics, and by sources minted in the current pass; exhaustion throws `IllegalStateException` (lines 113-123, 127).
6. Candidates are masked to 32 bits (lines 117, 126); the default generator is a random long below 2^32.
7. `allocatedSsrcs` exposes all allocated synthetic SSRCs (lines 110-111).
1. Structure (citation-gate pass, grep-verified): the file declares `TranslationSourceManager` (TranslationSourceManager.kt:51).

## Rust design

Direct port into the `focus` crate: `TranslationSourceManager { allocated: HashMap<String, HashMap<String, Source>> }` with an injectable SSRC generator (`Box<dyn FnMut() -> u32>` or a `rand` closure for tests). No locking: the owning `ConferenceTranslationManager` port runs inside the conference actor. Keep the retry-and-throw mint semantics exactly; the SSRC space is 32-bit and the throw is the upstream safety valve (fact 5).

## Performance opportunities

none applies: the map rebuild is O(senders x languages) per request change, which is tiny and control-plane only. The `mintSsrc` used-set construction per candidate is bounded by 1000 attempts on small maps.

## Tests and fixtures

Port `TranslationSourceManagerTest` (tests_to_port). It already covers naming, stability, and pruning through the injectable generator. No fixtures: the type is pure.

## Open questions

none
