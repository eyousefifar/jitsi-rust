---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt
lang: kt
loc: 77
kind: test
priority: 2
target: focus
subsystem: focus.muc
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"

---
## Purpose

Spec for the `MemberRole` enum: ordering, moderator/owner rights, and Smack role/affiliation mapping.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]. Exhaustively pairs Smack roles and affiliations, including nulls.

## Behavior notes

1. Ordering is VISITOR > PARTICIPANT > MODERATOR (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt:35-41).
2. `hasModeratorRights` is true only for MODERATOR and OWNER; `hasOwnerRights` only for OWNER (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt:42-53).
3. `fromSmack` maps affiliation admin->MODERATOR, owner->OWNER, else role moderator->MODERATOR, participant->PARTICIPANT, otherwise VISITOR (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRoleTest.kt:54-70).

## Rust design

Port as a Rust enum with `Ord` in VISITOR < PARTICIPANT < MODERATOR < OWNER order and a `from_smack(role: Option<MucRole>, affiliation: Option<MucAffiliation>)` constructor. Keep the mapping table exact.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
