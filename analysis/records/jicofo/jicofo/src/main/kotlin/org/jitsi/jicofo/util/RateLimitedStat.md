---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt
lang: kt
loc: 107
kind: source
priority: 2
target: focus
subsystem: control.util
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt]]"
---
## Purpose

An int statistic whose change callback fires at most once per `changeInterval` (RateLimitedStat.kt:27-35). Used for the visitor-count notification per conference.

## In the system

`JitsiMeetConferenceImpl.visitorCount` is a `RateLimitedStat(VisitorsConfig.config.notificationInterval, ...)` (JitsiMeetConferenceImpl.java:158); the callback pushes the visitor count update into the room. The injected `Clock` makes time deterministic in tests (RateLimitedStat.kt:34, RateLimitedStatTest.kt:52).

## Behavior notes

1. Reads are cheap and lock-guarded (RateLimitedStat.kt:44-45).
2. Writes and `adjustValue` update the value under the lock, then decide whether to report now, schedule a trailing report, or skip (RateLimitedStat.kt:46-70).
3. Report suppression: if a scheduled update task already exists, no new one is created (RateLimitedStat.kt:77-80). If less than `changeInterval` passed since the last report, one trailing task is scheduled at `lastChanged + interval` (82-91).
4. When the interval has passed, the value reports immediately, outside the lock (46-57, 96-104).
5. `reportChanged` snapshots the value, sets `lastChanged`, and clears the pending task under the lock, then calls `onChanged` (RateLimitedStat.kt:96-104).
6. `stop` cancels the pending task without interrupting (RateLimitedStat.kt:106).
7. Net effect: bursts collapse into at most two callbacks per interval — the first change and one trailing summary.

## Rust design

`struct RateLimitedStat` with a `Mutex` state and a stored `tokio::task::JoinHandle` for the trailing notification; inject `Clock` as a trait for tests. Port the suppression rule exactly (one trailing task max), because it bounds the visitor-update message rate the room sees.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | The whole class exists to bound the callback rate. |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/util/RateLimitedStatTest.kt` (fake clock; immediate, suppressed, and trailing-report cases).

## Open questions

none
