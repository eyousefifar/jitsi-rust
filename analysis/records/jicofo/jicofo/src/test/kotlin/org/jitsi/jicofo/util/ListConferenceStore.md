---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/ListConferenceStore.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/util/ListConferenceStore.kt
lang: kt
loc: 32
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceStore.kt]]"

---
## Purpose

Trivial `ConferenceStore` over an ArrayList for tests.

## In the system

Implements lookup by room JID; pin/unpin are no-ops (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/ListConferenceStore.kt:26-32).

## Behavior notes

1. `getConference` finds by roomName; `getPinnedConferences` is always empty; pin/unpin do nothing (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/util/ListConferenceStore.kt:27-31).
1. Structure (citation-gate pass, grep-verified): the file declares `ListConferenceStore` (ListConferenceStore.kt:25).

## Rust design

No port. A `HashMap<Jid, Conference>` in Rust tests plays this role.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: drop (test store; pinning behavior is covered by the production type's own record).

## Open questions

none.
