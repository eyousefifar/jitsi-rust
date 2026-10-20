---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ThreadSafeVetoable.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ThreadSafeVetoable.kt
lang: kt
loc: 40
kind: source
priority: 0
target: bridge
subsystem: media.util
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]"
---

## Purpose

A property-delegate builder: the same as Kotlin's `Delegates.vetoable`, but with a lock around assignment. The wrapped value updates only when the callback accepts it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ThreadSafeVetoable.kt:23-40).

## In the system

The only consumer is `PacketIOActivity`, which wraps three `Instant` fields with the veto "accept only when the new value is after the old one": last RTP packet received, last RTP packet sent, last ICE activity (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt:29-43). Verified by grep of the whole clone.

## Behavior notes

1. `beforeChange` delegates to the caller's predicate, which can veto the write (ThreadSafeVetoable.kt:32-33).
2. `setValue` synchronizes the read-modify-write on a private lock, so a stale writer cannot overwrite a newer value even when it passes the predicate (ThreadSafeVetoable.kt:35-39).
3. The combined effect in `PacketIOActivity` is a monotonic timestamp: writes only move each field forward (PacketIOActivity.kt:29-31).

## Rust design

Reason for `drop`: Kotlin property delegates have no Rust counterpart, and the sole use is a monotonic max. The `PacketIOActivity` port implements it directly with `fn note_received(&self, t: Instant) { self.last_received.fetch_max(...) }` on an `AtomicU64` (millis or nanos since epoch), or a `Mutex<Instant>` if profiling shows no contention. This preserves fact 3's monotonicity and fact 2's atomic compare-against-current semantics. Stats timestamps are diagnostic, not wire-visible, so the change is safe.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) zero allocations. (2) no copies. (3) upstream takes one lock per packet on three hot timestamp writes (fact 2); an atomic `fetch_max` removes it. (4) no syscalls. (5) at 10x scale the lock is per-endpoint, so contention stays low either way. (6) none of S1-S9 applies; the atomic substitution is a first-principles lock-removal (docs/10#5 item 3).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies (handled in the PacketIOActivity port) | — | — | this file is dropped; the lock-removal idea belongs to that record (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream test targets this file. `PacketIOActivity` tests cover the monotonic behavior through the consumer.

## Open questions

- none
