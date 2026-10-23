---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt
lang: kt
loc: 181
kind: test
priority: 2
target: focus
subsystem: control.jibri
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"

---
## Purpose

Spec for jibri instance selection from brewery presence: health, idleness, selection timeout, and failure memory.

## In the system

Drives `JibriDetector.selectJibri` with three member doubles and a FakeClock.

## Behavior notes

1. Selection requires idle AND healthy; none-healthy or none-idle yields null (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt:62-70).
2. A selection puts an instance into a select-timeout; after 3 concurrent selections the 4th returns null until the timeout lapses (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt:78-96).
3. `instanceFailed` excludes an instance for a failure timeout, decays over time, and is cleared by fresh presence (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt:97-126).

## Rust design

Port as `crates/focus::jibri` detector with per-instance `last_failure` timestamps and a selection-timeout set, all on injected time.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the failure/timeout timeline at jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/JibriDetectorTest.kt:97-126 (SELECT_TIMEOUT and FAILURE_TIMEOUT elapse points).

## Open questions

none.
