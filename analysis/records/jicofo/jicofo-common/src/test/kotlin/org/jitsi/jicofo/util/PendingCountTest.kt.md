---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt
lang: kt
loc: 100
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
---

## Purpose

Pins `PendingCount`: counting pending events, counting down on occurrence, time-based expiry, and the no-negative invariant.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt]]. PendingCount tracks in-flight invites/muc-join work; ChatRoomImpl uses it for pending member counts. Tests run with a `FakeClock`, so expiry is deterministic (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt:31-32).

## Behavior notes

1. `eventPending` increments (0 to 1 to 2) and `eventOccurred` decrements (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt:34-48).
2. With expiration 15 s, a pending event vanishes 20 s after it was created; a second event created at the 10 s mark outlives the first (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt:50-62).
3. Occurred events also expire: after `pending, occurred` the count drops only when both timestamps age out, in two 10 s steps (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt:64-77).
4. The count never goes negative even with more occurrences than pendings (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/util/PendingCountTest.kt:79-97).

## Rust design

Port into `crates/focus::util` tests. Replace `FakeClock` with an injected `Instant` source (a `Clock` trait or passing `now` into methods) so the same elapse sequences (10 s, 10 s, 10 s against a 15 s expiration) run without real sleeping.

## Performance opportunities

None applies. Test file; util used off the media path.

## Tests and fixtures

decision: port. This record is the test; add to `tests_to_port` of [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/PendingCount.kt]] when its source record is written (it is still `todo`, so the source is linked directly here). No fixtures.

## Open questions

none.
