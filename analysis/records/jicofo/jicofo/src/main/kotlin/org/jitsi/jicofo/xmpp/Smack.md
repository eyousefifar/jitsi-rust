---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt
lang: kt
loc: 171
kind: source
priority: 1
target: focus
subsystem: control.xmpp-stack
status: done
decision: adapt
risk: medium
requirements: [R-fc-001]
touchpoints: ["Jingle (XEP-0166)", "`mute`"]
rust_crates: [tokio-tungstenite, quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"

---
## Purpose

`Smack.kt` configures the Smack XMPP engine for jicofo and registers every protocol extension provider the focus parses (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:59-81, 83-171). In the Rust port this role is split between the `xmpp` connection layer and `crates/protocol` type registry.

## In the system

`JicofoServices` calls `initializeSmack()` once at startup, before any connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:60). `XmppProvider` then builds connections on these defaults (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt:51). `registerXmppExtensions` is also public for tests that need providers without a connection (jicofo:.../Smack.kt:83).

## Behavior notes

1. `initializeSmack` delegates base setup to `org.jitsi.xmpp.Smack.initialize`, optionally with jitsi JID validation, per `XmppConfig.useJitsiJidValidation` (jicofo:.../Smack.kt:59-60).
2. Client identity: entity caps node `http://jitsi.org/jicofo` (jicofo:.../Smack.kt:62). Default IQ reply timeout 15 s, per-connection overridable (jicofo:.../Smack.kt:65). This is the timeout every blocking IQ send in the codebase inherits.
3. Reconnection: enabled by default with a fixed 2 s delay, justified by few local connections (jicofo:.../Smack.kt:67-70). GSSAPI SASL is unregistered so PLAIN/ANONYMOUS win (jicofo:.../Smack.kt:73-74).
4. Stream management with resumption is enabled by default (jicofo:.../Smack.kt:77-78). This is what `VisitorConnectionMonitor` and the conference reconnect semantics depend on.
5. `registerXmppExtensions` wires providers for: conference IQ, login-url/logout, graceful/forceful shutdown, colibri stats, health, ice-state, bridge-session, jibri IQ and status extensions, user info, participant region, stats-id, codec list, Jingle IQ, json-message, features, client requirements, client version, Rayo, mute IQs (via `org.jitsi.xmpp.Smack.registerMuteIqProviders`), start-muted, audio/video-muted presence, and colibri2 providers (jicofo:.../Smack.kt:83-171). This list is the de-facto inventory of wire elements the focus must parse; docs/04 sections 3-5 mirror most of it.

## Rust design

`decision: adapt`. Smack is replaced by the `xmpp` crate connection layer (tokio + quick-xml). Port the constants, not the registry: the 15 s IQ timeout, the 2 s reconnect delay, stream-management resumption on, and the caps node string are each load-bearing for behavior parity with the reconnection semantics in `JitsiMeetConferenceImpl` and `VisitorConnectionMonitor` (facts 2-4). Extension parsing lives in `crates/protocol` as typed structs; registration order disappears. JID validation mode maps to a config flag selecting the strict JID parser.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Global parse-dispatch table built once at startup (upstream builds provider objects per registration call, jicofo:.../Smack.kt:84-170) | One-time cost; lookup is a hash by (element, namespace) | low | Checklist item 1: per-stanza dispatch cost drops to one hash lookup; see docs/10 S6 for the decode-path principle |

## Tests and fixtures

No upstream tests; Smack configuration is exercised through every other suite. Fixtures: none specific; the wire fixtures of the consuming records cover the providers listed in fact 5.

## Open questions

1. Whether stream-management resumption state is observable by the XMPP server in a way tests must assert (reconnect-join vs resume). Resolve with the Prosody-side records in the xmpp crate work. Unverified here. resolved: server-side SM state is observable and cloned: reference/prosody/plugins/mod_smacks.lua tracks hibernated sessions/resumption; the xmpp crate asserts against the ported plugin behavior
