---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt
lang: kt
loc: 54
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
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt]]"

---
## Purpose

Mock Smack connection that routes sent IQs to an overridable `handleIq` and supplies a real `StanzaFactory`.

## In the system

Base class for the XMPP fakes in this corpus; [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppProvider.kt]] wraps it. `handleIq` returning null models a timeout/no-reply.

## Behavior notes

1. `sendStanza`/`trySendStanza` hand IQs to `handleIq`; non-IQ stanzas are swallowed (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt:35-44).
2. `createStanzaCollectorAndSend` wraps the reply of `handleIq` in a collector (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt:27-33).
3. Stanza IDs come from an incrementing counter (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt:46-50).

## Rust design

No port. The Rust XMPP layer gets a `trait IqResponder` test double instead of a Smack mock.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
