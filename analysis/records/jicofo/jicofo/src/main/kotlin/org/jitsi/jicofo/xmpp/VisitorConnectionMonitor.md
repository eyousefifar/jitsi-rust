---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt
lang: kt
loc: 68
kind: source
priority: 1
target: focus
subsystem: control.visitors
status: done
decision: port
risk: medium
requirements: [R-fc-001, R-fc-002]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitorTest.kt]]"

---
## Purpose

`VisitorConnectionMonitor` watches the XMPP connections to visitor nodes. When a stream reconnects without resumption, the visitor node has lost jicofo's MUC state, so the callback discards the stale per-node rooms (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt:25-34).

## In the system

`XmppServices` constructs it over all visitor connections with `FocusManager.visitorConnectionReset` as the callback (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:64-66). `FocusManager` fans the reset out to every conference (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:393-399), and each conference drops and re-joins its room on that node (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2216-2232).

## Behavior notes

1. Only the `authenticated(connection, resumed=false)` event matters; a resumed stream means the node kept the session and the MUCs are still joined (jicofo:.../VisitorConnectionMonitor.kt:45-49).
2. The callback runs on the IO pool, not on Smack's listener thread, and exceptions are caught and logged (jicofo:.../VisitorConnectionMonitor.kt:51-58).
3. One listener per visitor provider, keyed by the connection config name; the name is what the conference-side room map uses (jicofo:.../VisitorConnectionMonitor.kt:42-44, 61-62).
4. `shutdown` removes every listener (jicofo:.../VisitorConnectionMonitor.kt:65-67).
5. The class doc states the key invariant: Smack does not re-join MUCs or update its own state after a non-resumed reconnect, so this is the only notification (jicofo:.../VisitorConnectionMonitor.kt:31-34).

## Rust design

A small module in the `focus` crate: per visitor connection, subscribe to the connection's reconnection event stream; on authenticated-without-resume, spawn a task that calls the reset callback with the node name (facts 1-3). The Rust connection layer must expose the same resumed/not-resumed distinction — without it, stale visitor rooms are a correctness bug, not a perf issue. Keep the async hop off the connection reader task (fact 2) so a slow reset cannot stall the XMPP reader.

## Performance opportunities

None applies. Event fires at most once per visitor-node reconnect; the work is a fan-out discard.

## Tests and fixtures

Port `VisitorConnectionMonitorTest.kt` (resumed vs not-resumed, exception containment). No fixtures; behavior is internal event handling.

## Open questions

1. Whether a non-resumed reconnect must also re-publish focus presence to rooms on other nodes. Upstream handles that in the conference (`discardVisitorChatRoom`), not here. Confirm in the JitsiMeetConferenceImpl-notes when porting visitors. resolved: the conference side re-publishes presence on visitor room discard — documented in the JitsiMeetConferenceImpl-notes record (corpus complete)
