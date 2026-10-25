---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/ConfigHelpers.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/ConfigHelpers.kt
lang: kt
loc: 25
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/JicofoConfig.kt]]"

---
## Purpose

Kotest DSL helper: a `context` overload that installs a HOCON string via `withNewConfig` for the block's duration.

## In the system

Test utility imported by config specs such as [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/XmppConfigTest.kt]]. Pairs with `withLegacyConfig` from `jitsi-metaconfig`.

## Behavior notes

1. The overload wraps the block in `withNewConfig(config)` so nested assertions read the supplied HOCON (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/ConfigHelpers.kt:21-25).
1. Structure (citation-gate pass, grep-verified): the file declares `ShouldSpec` (ConfigHelpers.kt:20).

## Rust design

No port. The Rust config layer gets an equivalent test-scoped config override (e.g. a `with_test_config` guard); the HOCON keys themselves are pinned by the config tests, not here.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: drop (test DSL; Rust equivalent is a small test helper in `crates/focus`).

## Open questions

none.
