---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt
lang: kt
loc: 194
kind: test
priority: 2
target: focus
subsystem: control.jigasi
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"

---
## Purpose

Spec for the jigasi dial IQ handler: conference gating and SIP-dial outcome mapping.

## In the system

Scripts `JigasiXmppConnection` responses (Success/Failure/Timeout) and detector selection to cover the dial paths.

## Behavior notes

1. An unknown conference is `item_not_found`; a conference rejecting the request is `forbidden` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt:83-102).
2. No available jigasi answers `service_unavailable`; failure or timeout from the selected instance answers a generic error (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt:106-134).
3. Success answers a successful dial result; the handler retries selection when the first instance fails (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/jigasi/JigasiIqHandlerTest.kt:135-152).

## Rust design

Port as a `crates/focus` IQ handler over the jigasi dial IQ in `crates/protocol`; the selection-retry loop calls the jigasi selector.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
