---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/JsonAssertions.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/JsonAssertions.kt
lang: kt
loc: 27
kind: test
priority: 2
target: focus
subsystem: focus.testing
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

---
## Purpose

One-line assertion that a `JsonNode` serializes without throwing.

## In the system

Test utility used by IQ/JSON serialization specs to exercise Jackson writers.

## Behavior notes

1. `shouldBeValidJson` calls `toString()` and lets a thrown exception fail the test (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/JsonAssertions.kt:25-27).
1. Structure (citation-gate pass, grep-verified): see `justification` (JsonAssertions.kt:23).

## Rust design

No port. Rust serde serialization already fails loudly; a `serde_json::to_string(...).unwrap()` plays the same role.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
