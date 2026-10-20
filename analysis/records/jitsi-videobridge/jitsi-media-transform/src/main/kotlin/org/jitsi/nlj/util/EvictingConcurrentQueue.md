---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/EvictingConcurrentQueue.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/EvictingConcurrentQueue.kt
lang: kt
loc: 29
kind: source
subsystem: media.util
priority: 0
target: bridge
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links: []
---

## Purpose

A concurrent FIFO that evicts its oldest element when an insert would exceed a maximum size.

## In the system

Nothing uses it. A grep over every `.kt` and `.java` file in `reference/jitsi-videobridge` (all modules, main and test) finds the class only at its own definition (verified by grep, 2026-10-20; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/EvictingConcurrentQueue.kt:20). It is dead code upstream.

## Behavior notes

1. It extends `ConcurrentLinkedQueue` and stores `maxSize` (EvictingConcurrentQueue.kt:20).
2. `add` appends through the parent class, then checks `size > maxSize` and polls the oldest element; the comment argues that the check on every add keeps the queue at most one over the max (EvictingConcurrentQueue.kt:21-28).
3. `size` is `ConcurrentLinkedQueue.size`, which is not a constant-time operation in the JDK (EvictingConcurrentQueue.kt:23). `unverified`: cited from JDK knowledge, not from this repository.

## Rust design

Drop. Reason: no caller exists anywhere in the upstream repository (In the system), so porting it would add untested code with no consumer and no requirement coverage. If a bounded FIFO need appears during the port, `std::collections::VecDeque` with an explicit capacity check, or `tokio::sync::mpsc` with a bound (R-mx-006), covers the behavior with less machinery. Removing it cannot affect wire compatibility because nothing on any wire path reaches it.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the file sits on no data path (no callers). Allocations, copies, locks, syscalls: not applicable. At 10x scale: not applicable. No technique from docs/10 sections 2, 3, or 4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Dead code; dropping it is the whole decision |

## Tests and fixtures

None. Upstream ships no test for this class (no `EvictingConcurrentQueueTest` exists in `jitsi-media-transform/src/test`, verified by directory listing, 2026-10-20).

## Open questions

- none
