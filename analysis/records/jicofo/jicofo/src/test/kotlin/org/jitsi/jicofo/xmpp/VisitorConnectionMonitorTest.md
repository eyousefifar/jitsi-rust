---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt
lang: kt
loc: 82
kind: test
priority: 2
target: focus
subsystem: control.visitors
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt]]"

---
## Purpose

Spec for detecting visitor-node XMPP reconnects that did not resume their stream.

## In the system

Feeds `authenticated(resumed)` events from mock providers into the monitor and collects reported node names.

## Behavior notes

1. A resumed stream reports nothing; a non-resumed one reports the node (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt:48-58).
2. Only the reconnecting node is reported; every reset is reported (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt:59-71).
3. After `shutdown()` no resets are reported (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt:73-80).

## Rust design

Port as a small `crates/focus` component hooked to XMPP connection-authenticated events; consumers trigger the visitor-connection-reset flow.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
