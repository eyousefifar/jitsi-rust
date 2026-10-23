---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt
lang: kt
loc: 130
kind: test
priority: 2
target: focus
subsystem: control.iq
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"

---
## Purpose

Spec for which room JIDs `ConferenceIq` accepts: conference MUC domain, tenant sub-domains, breakout domains, reserved rooms.

## In the system

Acceptance check for [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]].

## Behavior notes

1. Rooms under `conference.<domain>` and tenant sub-domains `conference.<tenant>.<domain>` are accepted; look-alike and sibling domains are rejected, including suffix tricks like `conference.example.com.evil.net` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt:49-66).
2. Reserved rooms (breweries) are always rejected (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt:67-69).
3. The breakout domain is accepted only once discovered; while discovery is pending every domain is accepted (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt:70-93).
4. Production-shaped domains (`conference.8x8.vc`, per-tenant breakout) follow the tenant rule (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt:94-107).
5. Additional domains are honored; a disabled filter accepts any domain but still rejects reserved rooms; a dot-less conference domain matches exactly (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilterTest.kt:108-128).

## Rust design

Port as a `RoomFilter` in `crates/focus` returning `Result<(), RejectionReason>`; the tenant/breakout match must be label-bound (no substring matches).

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
