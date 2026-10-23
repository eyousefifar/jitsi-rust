---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt
lang: kt
loc: 89
kind: test
priority: 2
target: focus
subsystem: control.client-protocol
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt]]"

---
## Purpose

Spec for `ConferenceRequest` JSON and `conference` IQ (jicofo `conference` namespace) round-trips.

## In the system

Acceptance check for [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt]], the client-facing conference request model.

## Behavior notes

1. `toJson` omits absent fields: a room-only request serializes to exactly `{"room":"r@example.com"}` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt:47-50).
2. Full JSON round-trip preserves room, ready, sessionId, identity, machineUid, vnode, focusJid, and properties (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt:52-70).
3. `toConferenceIq`/`fromConferenceIq` round-trips all fields including `properties` as name/value pairs (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt:72-87).

## Rust design

Port as a serde struct with `skip_serializing_if` for absent fields plus conversions to/from the `conference` IQ model in `crates/protocol` (`jitsi:conference` namespace, docs/04).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the two JSON strings at jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceRequestTest.kt:48-50 and the full object at 25-34.

## Open questions

none.
