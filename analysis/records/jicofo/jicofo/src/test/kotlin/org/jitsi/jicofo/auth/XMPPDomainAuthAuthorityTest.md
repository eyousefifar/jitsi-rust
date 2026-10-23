---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt
lang: kt
loc: 224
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"

---
## Purpose

Scenario spec for XMPP-domain authentication: session issuance, guest vs auth domain, machine-UID binding, and stolen sessions.

## In the system

Drives `ConferenceIqHandler.handleConferenceIq` with a real `XMPPDomainAuthAuthority`; each CASE is a full ConferenceIq exchange.

## Behavior notes

1. A guest-domain user with no session for a non-existent room gets `not-authorized` (CASE 1, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:60-72).
2. An auth-domain user gets a new sessionId (CASE 2, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:76-92).
3. A guest-domain user may join an existing room without a session (CASE 3, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:94-109) and reuse a valid sessionId (CASE 4, lines 111-126).
4. An invalid sessionId returns an error carrying the `session-invalid` extension (CASE 5, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:128-147).
5. A sessionId from another machine UID, a stolen session, missing machine UID, and creating a session without a machine UID all get `not-acceptable` (CASES 6-9, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:149-203).
6. The same auth user with a different machine UID gets a distinct session (CASE 10, jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:205-222).

## Rust design

Port the auth authority as a session map `(machine_uid, auth_jid) -> session_id` in `crates/focus`; the error variants (not-authorized / not-acceptable / session-invalid extension) are wire behavior stock clients parse.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the ten ConferenceIq cases; the `session-invalid` error extension must exist in `crates/protocol`.

## Open questions

none.
