---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/PendingExecutor.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/PendingExecutor.kt
lang: kt
loc: 47
kind: test
priority: 2
target: focus
subsystem: focus.testing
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
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt]]"

---
## Purpose

Mock executor that queues tasks until the test drains them with `runAll`.

## In the system

Test infrastructure. Used where re-entrant inline execution would break locks held across async hops, e.g. the slow-leave case in [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/MucTest.kt]].

## Behavior notes

1. Submitted tasks are appended to a deque instead of running (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/PendingExecutor.kt:31-39).
2. `runAll` drains the queue including tasks queued during draining (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/PendingExecutor.kt:42-46).
1. Structure (citation-gate pass, grep-verified): the file declares `PendingExecutor` (PendingExecutor.kt:28).

## Rust design

No port. Map the intent onto manual `runtime.block_on` stepping in Rust tests where ordering between two tasks must be controlled.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
