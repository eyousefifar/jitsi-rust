---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt
lang: kt
loc: 33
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]]"
---

## Purpose

Shared Kotest project config for the jicofo-common test module. It runs once before all tests and disables global side effects that would leak between specs. It pins no behavior; it makes the other tests hermetic.

## In the system

Test infrastructure only. The class name is unique across jicofo modules because the modules share packages (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt:22-24).

## Behavior notes

1. Metaconfig caching is disabled for tests, because config caching exists only for performance and tests must be free to change config (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt:26-28).
2. The metrics container runs with name-conflict checks off and periodic metric updates disabled during tests (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoCommonKotestProjectConfig.kt:30-31).

## Rust design

Port as a shared test-support helper in `crates/focus` (for example `crates/focus/tests/support.rs`) invoked from each integration test's `main` or a common init function. Rust has no config cache and no global metrics updater by default, so the helper mostly documents invariants and is a no-op guard. This is scaffolding, not a unit test; `tests_to_port` stays empty with this paragraph as the reason.

## Performance opportunities

None applies. Test-only setup code.

## Tests and fixtures

decision: port. Port the intent (hermetic test globals) into the `crates/focus` test-support module; there is no behavior to port as a test. Config-string tests such as [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/JicofoConfigTest.kt]] depend on this setup.

## Open questions

none.
