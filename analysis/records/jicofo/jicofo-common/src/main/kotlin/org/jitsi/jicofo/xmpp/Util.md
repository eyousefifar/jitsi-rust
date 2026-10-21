---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt
lang: kt
loc: 76
kind: source
priority: 1
target: focus
subsystem: control.xmpp
status: done
decision: port
risk: medium
requirements: [R-fc-001]
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-selector/src/main/java/org/jitsi/jicofo/bridge/JvbDoctor.java]]"
---

## Purpose

Three XMPP helpers: client-proxy JID unwrapping, fire-and-forget stanza send, and a blocking request/response IQ send (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt:33-76).

## In the system

`parseJidFromClientProxyJid` is called by `ConferenceIqHandler` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:289) and `AuthenticationIqHandler` (AuthenticationIqHandler.kt:64, 83) to recover the real client JID behind the mod_client_proxy component. `tryToSendStanza` is the standard fire-and-forget send (JingleSession.kt:219, 245, 302, 333, 344). `sendIqAndGetResponse` is the blocking send used by `JingleSession.replaceTransport` and `initiateSession` (JingleSession.kt:276, 374) and by `JvbDoctor` (JvbDoctor.java:217-240).

## Behavior notes

1. `parseJidFromClientProxyJid` returns the input unchanged when no client proxy is configured (jicofo:.../Util.kt:47).
2. When the JID's domain equals the client-proxy component domain, it parses the resource part as the original JID; any stringprep failure returns the original JID (jicofo:.../Util.kt:49-58).
3. `tryToSendStanza` swallows `NotConnectedException` and `InterruptedException` and logs them at error level; the caller never learns of the failure (jicofo:.../Util.kt:61-67).
4. `sendIqAndGetResponse` creates a stanza collector, blocks the calling thread on `nextResult()`, and always cancels the collector in a `finally` (jicofo:.../Util.kt:69-76). The timeout comes from the connection's `replyTimeout`, set by `XmppProvider` after registration (XmppProvider.kt:262-264).

## Rust design

`parse_jid_from_client_proxy_jid(client_proxy: Option<&DomainBareJid>, jid: &Jid) -> Jid` as a pure function with the same fallback rules (facts 1-2). `try_to_send_stanza` becomes a method on the connection handle that enqueues the stanza and logs send errors; enqueue failures are logged, not propagated, to match fact 3. `send_iq_and_get_response` returns a `oneshot::Receiver<Option<Iq>>` the caller awaits; the replyTimeout from `XmppConfig` becomes the `tokio::time::timeout`. This removes the pooled-thread blocking of fact 4.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the thread-blocking collector (`nextResult()`, Util.kt:69-76) with a per-request oneshot awaited on the caller's async task | No parked thread per in-flight IQ; timeouts free tasks instead of pool threads | low | Checklist item 3: join storms and ICE restarts issue many concurrent IQs; `JvbDoctor` and every `JingleSession` use this path |

The other two helpers are not hot. None of the section 2 packet-path techniques apply.

## Tests and fixtures

No upstream test for this file. `decision: port` reason: the helpers are thin and covered indirectly by the `JingleSession` and `ConferenceIqHandler` ports. Add one unit test for fact 2's proxy unwrapping (matching and non-matching domain, bad resourcepart).

## Open questions

none
