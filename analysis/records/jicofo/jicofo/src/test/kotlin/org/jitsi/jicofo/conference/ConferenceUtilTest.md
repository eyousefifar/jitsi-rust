---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt
lang: kt
loc: 95
kind: test
priority: 2
target: focus
subsystem: control.visitors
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"

---
## Purpose

Spec for visitor-node selection (`selectVisitorNode`) under capacity and connection-state constraints.

## In the system

Tests [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]] with two mock visitor XMPP providers.

## Behavior notes

1. With no nodes in use, any registered node is picked; a disconnected node is skipped (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt:44-52).
2. A node in use is reused while under `max-visitors-per-node`, then another node is chosen (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt:53-61).
3. A disconnected in-use node is not reused (prevents sending visitors to a restarting node), but is reused once reconnected, and is still a fallback when it is the only node (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt:62-77).
4. When all nodes are down, one is still selected (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt:79-86); with none configured the result is null (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceUtilTest.kt:87-91).

## Rust design

Port as a pure selection function in `crates/focus` over `(name, registered, visitor_count)` tuples; keep the fallback tiers exactly.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
