---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt
lang: kt
loc: 33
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

Kotest project config for the jicofo-selector test module.

## In the system

Runs before all selector specs. Disables metaconfig caching so each spec can install fresh HOCON (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt:26-28), and turns off metrics name-conflict checks and periodic metric updates (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt:30-31).

## Behavior notes

1. Config caching is disabled for tests (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt:26-28).
2. Metrics registration skips name-conflict checks and periodic updates (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/JicofoSelectorKotestProjectConfig.kt:30-31).

## Rust design

No port. Rust tests get fresh config per test by construction; note the intent, not the class.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
