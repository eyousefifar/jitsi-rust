---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt
lang: kt
loc: 86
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt]]"
---

## Purpose

Pins `WeakValueMap`: basic map operations plus weak-value semantics, where an entry disappears once no strong reference to the value remains.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt]], a GC-backed cache utility. The test constructs the map with `cleanInterval = 2` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt:36) and warns that test values must avoid interning (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt:26).

## Behavior notes

1. `get`, `containsKey`, `values`, and `remove` behave like a normal map while values are strongly held (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt:38-58).
2. A value held only inside the map is garbage-collectable; after `System.gc()` the `weak` entry is gone from `get`, `containsKey`, and `values`, while a strongly held `strong` entry survives (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt:59-83).
3. Collection is polled for up to 501 GC attempts with 10 ms sleeps, then asserted (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/WeakValueMapTest.kt:67-75).

## Rust design

Port into `crates/focus::util` tests using `std::sync::Weak` values in a `HashMap<K, Weak<V>>`. Determinism replaces GC polling: `drop` the strong `Arc` explicitly, then assert the entry resolves to `None` (and is purged on next access/cleanup). The `System.gc()` loop and `cleanInterval` have no Rust equivalent; document that in the ported test.

## Performance opportunities

None applies. Test file; util used off the hot path.

## Tests and fixtures

decision: port. This record is the test; add to `tests_to_port` of [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/WeakValueMap.kt]] when its source record is written (it is still `todo`, so the source is linked directly here). No fixtures.

## Open questions

Whether the Rust port keeps eager cleanup or lazily drops dead `Weak` entries on access; resolved by choosing the Rust map implementation (see source record when written).
