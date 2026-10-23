---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/KotestProjectConfig.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/KotestProjectConfig.kt
lang: kt
loc: 29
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

Kotest project config for the main jicofo test module.

## In the system

Disables metaconfig caching so specs can install fresh config, and disables metrics name-conflict checks (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/KotestProjectConfig.kt:21-28).

## Behavior notes

1. Config caching is disabled for the whole module (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/KotestProjectConfig.kt:22-25).
2. Metric registration skips name-conflict checks (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/KotestProjectConfig.kt:27).

## Rust design

No port. Test bootstrap only.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
