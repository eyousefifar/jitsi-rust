---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/NameableThreadFactory.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/NameableThreadFactory.kt
lang: kt
loc: 29
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
---

## Purpose

A `ThreadFactory` that names every thread it creates. It exists so executor threads show readable names in logs and thread dumps.

## In the system

Only `TaskPools` uses it. It names the two global pools: the cached IO pool gets `IO Pool-N` threads and the single-threaded recurring pool gets `Recurring Tasks Pool-N` (jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt:31-34).

## Behavior notes

1. The factory takes one `name` and produces threads named `"<name>-<n>"`, incrementing from 1 (jibri:src/main/kotlin/org/jitsi/jibri/util/NameableThreadFactory.kt:26-28).
2. The counter is a plain `var`, not atomic. It is safe only because pool construction is single-threaded at startup (NameableThreadFactory.kt:27-28).
3. Thread names are diagnostics only. No code reads them back; no behavior depends on them (unverified beyond a grep of `reference/jibri`, which found no reader).

## Rust design

Drop reason: this is JVM executor plumbing. Rust has no `ThreadFactory`; tokio names worker threads at runtime build time, and log context comes from `tracing` spans, not thread names. The observable output (log lines carrying a pool name) is reproduced by span fields like `pool = "io"`. Nothing here is wire-visible, so `decision: drop` loses no behavior. The consuming record is [jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]; its Rust design owns the naming decision.

## Performance opportunities

None applies. This file runs once at pool construction. No allocations after startup, no data path, no syscalls.

## Tests and fixtures

No upstream test exists and none is needed: the decision is drop, and thread naming is not a portable behavior. Reason `tests_to_port` is empty.

## Open questions

none.
