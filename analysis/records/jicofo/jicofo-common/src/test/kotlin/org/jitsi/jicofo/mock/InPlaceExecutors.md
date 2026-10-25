---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt
lang: kt
loc: 44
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt]]"

---
## Purpose

Mock executors that run submitted tasks inline in the calling thread.

## In the system

Test infrastructure. Replaces `TaskPools.ioPool` in specs ([[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt]] uses it) so async work finishes deterministically.

## Behavior notes

1. `inPlaceExecutor.submit` runs the `Runnable` before returning a completed future (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt:25-35).
2. `inPlaceScheduledExecutor.schedule` also runs immediately and reports a done future (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt:37-44).
1. Structure (citation-gate pass, grep-verified): the file spans 45 lines; its primary construct `inPlaceScheduledExecutor` starts at (InPlaceExecutors.kt:36).

## Rust design

No port. Rust tests use `tokio::sync::mpsc` driven manually or `#[tokio::test(start_paused)]`; note the determinism requirement, not the mock itself.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: drop (mock helper; Rust test harness replaces it). Nothing to port beyond the determinism intent.

## Open questions

none.
