---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt
lang: kt
loc: 58
kind: source
priority: 2
target: focus
subsystem: focus.runtime
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [std]
perf_items: 0
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt"]
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt]]"
---
## Purpose

Counts events that were triggered but may never happen, and expires them from the count after a timeout. The documented use case is visitors invited to a visitor chat room who have not joined yet (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt:26-29).

## In the system

Single user: `ChatRoomImpl.pendingVisitorsCounter`, constructed with `JicofoConfig.config.vnodeJoinLatencyInterval` as the timeout (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:97-99). `visitorInvited` calls `eventPending` (ChatRoomImpl.kt:113), the visitor's actual join calls `eventOccurred` (ChatRoomImpl.kt:671), and `getCount` feeds the room's visitor count (ChatRoomImpl.kt:148).

## Behavior notes

1. The pending total is a `RateTracker` with 100 ms buckets over the timeout; when a bucket expires, its count is subtracted from `occurredEvents`' complement — the pending total decays instead of leaking (PendingCount.kt:40-44).
2. `eventPending` adds one to the tracker; `eventOccurred` increments `occurredEvents` capped at the tracker's accumulated count, so the result never goes negative (PendingCount.kt:46-54).
3. `getCount` is accumulated-count minus occurred-events (PendingCount.kt:57).
4. All methods synchronize on `this`; the plain `Long` is safe because every access, including the tracker's `bucketExpired` callback, runs under that lock (PendingCount.kt:34-37).

## Rust design

`Mutex<Inner>` holding a `VecDeque<(Instant, u64)>` of pending events plus an occurred counter. Expiry happens lazily on access by dropping head entries older than the timeout, mirroring `RateTracker`'s compute-on-read model; no timer task is needed. A small injected `Clock` (like upstream's constructor parameter, PendingCount.kt:31-32) keeps tests deterministic.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Called once per visitor invite/join; allocation-free ring of timestamps already satisfies checklist item 1 (docs/10-performance-playbook.md#5). |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt`: pending, occurred, expiry decay, and the no-negative invariant. No fixtures needed.

## Open questions

none
