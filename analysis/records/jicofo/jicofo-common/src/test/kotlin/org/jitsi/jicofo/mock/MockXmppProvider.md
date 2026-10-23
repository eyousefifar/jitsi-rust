---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt
lang: kt
loc: 70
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
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockChatRoom.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt]]"

---
## Purpose

Mock `XmppProvider` with a room registry, settable registration state, and captured Smack connection listeners.

## In the system

Test infrastructure for specs that need multiple XMPP entities. `authenticated` replays the Smack reconnect callback so specs exercise re-registration.

## Behavior notes

1. `registered` mirrors the settable flag (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt:35-40).
2. `createRoom` lazily creates a `MockChatRoom` per JID (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt:40-41,68-69).
3. `authenticated(resumed)` sets registered and calls every captured `ConnectionListener` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt:62-66).

## Rust design

No port. The Rust provider is an actor; tests drive its connection-state transitions directly.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
