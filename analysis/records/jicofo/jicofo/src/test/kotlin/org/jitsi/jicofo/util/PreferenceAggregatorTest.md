---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt
lang: kt
loc: 109
kind: test
priority: 2
target: focus
subsystem: control.codec-selection
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt]]"
---

## Purpose

Kotest spec for `PreferenceAggregator`, the codec-preference intersection used when participants agree on a codec list. It pins when the callback fires and what the aggregated output is.

## In the system

Acceptance check named in the source record's `tests_to_port` (PreferenceAggregator.kt record not yet written). The aggregator's callback records each output list; internally each value tracks a count and a rank aggregate (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt:41-47,59-63).

## Behavior notes

1. No adds means the callback never fires (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:21-25).
2. One add fires the callback exactly once with that list; adding an identical list a second time does not fire again (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:26-38).
3. Removing the only preference makes the final output empty (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:39-45).
4. Output is the intersection: subsets shrink it to the minimal agreed set, both for subset ([vp8,h264]) and non-subset ([vp9,vp8]) additions (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:46-60).
5. Adding a superset does not re-fire the callback — the aggregate is unchanged (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:61-67).
6. Removing the preference that blocked a value returns that value to the aggregate (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:68-77).
7. Ordering follows the majority rank: two identical lists plus one reordered list keep the original order; on a 1-1 tie the consensus head ("vp9") still leads and the rest may come in any order (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:78-95).
8. Repeated values inside one preference list are deduplicated and must not corrupt counts or removal (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/PreferenceAggregatorTest.kt:96-107; dedupe at jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt:53).

## Rust design

Port as `crates/focus::util::preference_aggregator::tests`. Keep the same shape: a `HashMap<String, ValueInfo { count, rank_sum }>` plus a `Vec<String>` aggregate, recomputed on each add/remove, invoking a `Box<dyn Fn(&[String])>` callback only when the aggregate changes. Facts 7-8 are the subtle ones; port them as an ordered assertion plus an any-order assertion on the tail.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::util::preference_aggregator::tests`. Vectors worth keeping: ["vp9","vp8","h264"], ["vp8","h264"], ["vp9","vp8"], ["av1","vp9","vp8","h264"], and the reordered ["vp9","h264","vp8"]. No fixtures.

## Open questions

none
