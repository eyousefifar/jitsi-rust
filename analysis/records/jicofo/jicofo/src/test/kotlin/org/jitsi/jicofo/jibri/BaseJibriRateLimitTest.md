---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt
lang: kt
loc: 131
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"

---
## Purpose

Spec for the per-conference jibri start-request rate limit.

## In the system

Subclasses `BaseJibri` with counting handlers and a FakeClock; defaults are 5 requests per 5 minutes, 10 s apart.

## Behavior notes

1. Start requests are served until the budget is exhausted, then rejected with `resource_constraint` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt:95-105).
2. After the window passes, requests are served again (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt:107-117).
3. Requests faster than the minimum interval are rejected even within budget (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt:120-130).

## Rust design

Port as a token-bucket/interval limiter per conference room in `crates/focus::jibri` with injected clock; rejection maps to the `resource_constraint` stanza error.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: 10 requests at 15 s spacing -> exactly 5 served (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/jibri/BaseJibriRateLimitTest.kt:96-104).

## Open questions

none.
