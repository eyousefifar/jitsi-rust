---
id: jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt
repo: jicofo
path: jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt
lang: kt
loc: 42
kind: test
priority: 2
target: focus
subsystem: control.logging
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: ["XMPP stream (RFC 6120)"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]]"
  - "[[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/XmppPacketsFileHandler.java]]"
---

## Purpose

Pins the token redaction that PacketDebugger applies to logged XMPP stanzas. One Kotest `ShouldSpec` case.

## In the system

Acceptance check for [[jicofo:jicofo-common/src/main/java/org/jitsi/impl/protocol/xmpp/log/PacketDebugger.java]]. The redaction itself comes from `RedactColibri.redactToken` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt:24), shared with XmppPacketsFileHandler. This test proves logging never leaks the auth token.

## Behavior notes

1. A `ConferenceIq` carrying token `eyJhbGciOiJIUzI1NiJ9.super-secret-jwt` and room `room@conference.example.com` is redacted with `redactToken` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt:29-36).
2. The redacted XML must not contain the token, must keep `room="room@conference.example.com"`, and must contain `token="[redacted]"` (jicofo:jicofo-common/src/test/kotlin/org/jitsi/impl/protocol/xmpp/log/PacketDebuggerTest.kt:38-40).

## Rust design

Port into the `crates/focus` XMPP debug-logging test module. Redaction in Rust is a string/attribute-level pass over the serialized stanza before it reaches `tracing`; the test asserts on the rendered XML string, so it ports directly with no Smack dependency. The literal token and expected `token="[redacted]"` output are the vectors to keep verbatim.

## Performance opportunities

None applies. One redaction pass per logged stanza, test-only path.

## Tests and fixtures

decision: port. This record is the test; port it next to the `crates/focus` debug-logging port of PacketDebugger.java (source record decision is `adapt`, but the redaction behavior must still be pinned). Add to `tests_to_port` of the source record. No fixtures; the stanza is built in-test.

## Open questions

none.
