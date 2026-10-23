---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt
lang: kt
loc: 102
kind: test
priority: 2
target: focus
subsystem: focus.util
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt]]"

---
## Purpose

Spec for `RateLimitedStat`: immediate first report, batched updates within the interval.

## In the system

Acceptance check for [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt]] with a FakeClock and a capturing scheduler.

## Behavior notes

1. The first change after quiet reports immediately with no scheduled task (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt:63-67).
2. Changes within the interval schedule exactly one task and report the accumulated value when it runs (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt:68-82).
3. A change after the interval reports immediately again (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt:83-91).
4. `adjustValue` accumulates, including negatives (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt:92-100).

## Rust design

Port as a `crates/focus` metric wrapper: shared value plus an optional scheduled flush, driven by `tokio::time`. Used for stats that update per event but export at most once per interval.

## Performance opportunities

Stat updates happen per conference event; batching to one export per interval is the point of the type. Gain: fewer metric exports under churn. Risk: low.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
