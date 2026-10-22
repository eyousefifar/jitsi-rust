---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt
lang: kt
loc: 42
kind: source
priority: 1
target: bridge
subsystem: cc.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
---

## Purpose

The bridge-wide last-N value and its merge helper. Config key `videobridge.cc.jvb-last-n`; -1 means no limit (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt:24-34). `calculateLastN` takes the min of several last-N sources, treating -1 as "no constraint" (JvbLastN.kt:39-42).

## In the system

Two consumers. Allocation: `Prioritize` computes each endpoint's effective last-N as `calculateLastN(allocationSettings lastN, jvbLastNSingleton.jvbLastN, ...)` (cc/allocation/Prioritize.kt:92-94; the Prioritize record links this file). Load management: `JvbLoadManager` optionally creates a `LastNReducer` that lowers the bridge-wide value under load (load_management/JvbLoadManager.kt:147; LastNReducer.kt:35-40). The singleton is a mutable `@JvmField` global (JvbLastN.kt:36-37), which is how the reducer writes and allocation reads.

## Behavior notes

1. `defaultJvbLastN` loads once from config via metaconfig (JvbLastN.kt:30); `jvbLastN` starts at that value and is mutable at runtime (JvbLastN.kt:31).
2. -1 means "no limit" in both the stored value and the helper (JvbLastN.kt:27, 39-42).
3. `calculateLastN(-1, x) == x`; all -1 gives -1; the min of finite values wins (JvbLastN.kt:39-42).
4. The mutable global is not synchronized; the reducer writes it from a load-management thread while allocation reads it (JvbLastN.kt:31, 36-37 - unverified for memory-visibility guarantees beyond Kotlin/JVM semantics).

## Rust design

`struct JvbLastN(AtomicI32)` or a field on the shared bridge state read by the allocation task; `calculate_last_n(&[i32]) -> i32` as a pure function with the -1-is-unbounded rule (fact 3). Keep the reducer's ability to change it at runtime; allocation reads it per allocation run (Prioritize record's cadence), so relaxed atomics suffice.

## Performance opportunities

None applies. One integer read per allocation run (docs/10-performance-playbook.md#5 items 1-6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

## Tests and fixtures

No upstream test. Add unit tests for `calculate_last_n`: (-1,-1)->-1, (-1,5)->5, (3,5)->3 (fact 3). The LastNReducer record's tests cover the runtime mutation path.

## Open questions

none
