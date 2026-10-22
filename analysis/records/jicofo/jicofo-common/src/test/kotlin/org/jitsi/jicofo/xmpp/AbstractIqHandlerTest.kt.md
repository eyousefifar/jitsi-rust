---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt
lang: kt
loc: 117
kind: test
priority: 2
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: ["XMPP stream (RFC 6120)"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt]]"
---

## Purpose

End-to-end check that an `AbstractIqHandler` registered on two Smack connections receives every IQ (get and set) routed to either connection.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandler.kt]]. The class comment states the intent: this is the only test allowed to wait blindly on Smack's internal executors; all other suites inject IQs synchronously (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt:32-39).

## Behavior notes

1. Eight IQs (types get and set, addressed to jid1 and jid2) are fed through both connections via `mockProcessStanza`, so the handler must observe 16 deliveries (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt:51-71).
2. A `CountDownLatch(2 * requests.size)` counts each `handleRequest` that returns `AcceptedWithNoResponse`; the assertion waits up to 1 minute for all deliveries (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt:66-78,93-100).
3. The test connection subclass exposes Smack's `invokeStanzaCollectorsAndNotifyRecvListeners` as the injection point (jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/xmpp/AbstractIqHandlerTest.kt:103-117).

## Rust design

Port into `crates/focus::xmpp` tests. In Rust the dispatcher is owned code, so replace the latch with a `tokio::sync::mpsc` channel or `Barrier` of expected count, and a `MockConnection` handle feeding stanzas into the handler registration. Keep the 8-delivery matrix (2 types x 2 target JIDs x 2 connections) as the vector.

## Performance opportunities

None applies. Test file; dispatch cost is analyzed in the source record.

## Tests and fixtures

decision: port. Already listed in the source record's `tests_to_port`. May reuse a connection mock from [[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/MockXmppConnection.kt]] once that utility is ported. No fixtures.

## Open questions

none.
