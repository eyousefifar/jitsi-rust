---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt
lang: kt
loc: 151
kind: source
priority: 2
target: focus
subsystem: control.visitors
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt]]"
---

## Purpose

Aggregates preference lists (intended use: supported codecs of conference visitors) into one list supported by everyone, ordered by Borda-count consensus (PreferenceAggregator.kt:26-33).

## In the system

One instance per conference, `visitorCodecs`, in `JitsiMeetConferenceImpl` (JitsiMeetConferenceImpl.java:169, 356). Visitors add/remove their codec preferences as they join and leave; the aggregate feeds what the focus offers to the main room.

## Behavior notes

1. `addPreference` warns and de-duplicates repeated values before counting (PreferenceAggregator.kt:52-57).
2. State per value: `count` and `rankAggregate` (sum of positions). Adding bumps both by the list index (PreferenceAggregator.kt:58-64).
3. `removePreference` decrements and self-checks: negative count, missing value, negative rank aggregate, or a nonzero rank aggregate at count 0 all throw `IllegalStateException` (PreferenceAggregator.kt:71-101).
4. The aggregate is exactly the values whose `count == totalCount`, sorted ascending by `rankAggregate` (PreferenceAggregator.kt:129-134).
5. `onChanged` fires only when the aggregate changed, and it fires while holding the lock (PreferenceAggregator.kt:135-139; the upstream TODO about dropping the lock is at 137).
6. `reset` clears aggregate, count, and values (PreferenceAggregator.kt:106-112). `debugState` renders count, per-value rank info sorted, and the aggregate (114-127).
7. All state mutation is under a single monitor (PreferenceAggregator.kt:39, 57, 76, 107, 115).

## Rust design

`struct PreferenceAggregator { values: HashMap<String, ValueInfo>, ... }` guarded by a `Mutex`, with `on_changed: Box<dyn Fn(&[String]) + Send>`. Port the `check` invariants as `debug_assert!`s (they are internal consistency, not client-visible). Consider calling `on_changed` outside the lock to avoid callback re-entrancy; upstream explicitly notes the concern (line 137).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | O(distinct codecs) work per visitor join/leave; tiny. |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt` as the acceptance test (Borda ordering, unanimous filter, removal invariants).

## Open questions

- Where the aggregate is sent (visitor IQ / fmuc presence) is decided in the JitsiMeetConferenceImpl record, not here.
