---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt
lang: kt
loc: 145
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"

---
## Purpose

Spec for the role managers that grant MUC ownership: auto-owner election and authentication-based grants.

## In the system

Covers `AutoOwnerRoleManager` and `AuthenticationRoleManager` join/leave/authenticate flows.

## Behavior notes

1. AutoOwner elects the first eligible participant; skips jibri, jigasi, and visitors; a second owner is not elected while one exists; the owner is re-elected when they leave, not when others leave (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt:49-93).
2. AuthenticationRoleManager grants ownership to authenticated joins, on later authentication, and via explicit grantOwnership; unauthenticated users get nothing; the auth listener is removed when stopped (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManagerTest.kt:94-145).
1. Structure (citation-gate pass, grep-verified): the file declares `ChatRoomRoleManagerTest` (ChatRoomRoleManagerTest.kt:33).

## Rust design

Port as two role-grant strategies in `crates/focus` behind a small trait; grants drive MUC presence role updates.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
