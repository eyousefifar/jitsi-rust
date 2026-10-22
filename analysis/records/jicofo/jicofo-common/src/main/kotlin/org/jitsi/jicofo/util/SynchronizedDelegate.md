---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/SynchronizedDelegate.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/SynchronizedDelegate.kt
lang: kt
loc: 33
kind: source
priority: 2
target: focus
subsystem: focus.runtime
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

A Kotlin property delegate that guards a backing field's reads and writes with `synchronized(syncRoot)` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/SynchronizedDelegate.kt:23-32).

## In the system

No users. A full-repo grep for `SynchronizedDelegate` finds only this file — no main-source or test caller. The type exists as an unused utility.

## Behavior notes

1. `getValue`/`setValue` both take the caller-supplied `syncRoot` monitor, so several delegates can share one lock (SynchronizedDelegate.kt:23, 26-32).
2. No atomicity beyond the single field access: compound invariants need the caller's lock (SynchronizedDelegate.kt:26-32).

## Rust design

decision: drop. The file is dead code upstream, and Rust does not need the pattern: `Mutex<T>`/`RwLock<T>` field guards (or a `parking_lot` lock shared by reference) express the same idea in one line with no delegate machinery. No behavior is lost; a stock client cannot observe the difference.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Dropped file; no code runs. |

## Tests and fixtures

None exist upstream and none are needed; there is no behavior to preserve.

## Open questions

none
