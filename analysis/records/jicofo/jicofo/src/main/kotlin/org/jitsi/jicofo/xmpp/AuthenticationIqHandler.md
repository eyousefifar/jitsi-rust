---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt
lang: kt
loc: 101
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: medium
requirements: [R-fc-003]
touchpoints: ["`<login-url>` / logout IQs"]
rust_crates: [tokio, tracing, quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["auth-iq/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]]"

---
## Purpose

`AuthenticationIqHandler` serves the `login-url` get IQ and the logout set IQ on the client connection. It validates fields and delegates to the `AuthenticationAuthority` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AuthenticationIqHandler.kt:30-53).

## In the system

`XmppServices` constructs it only when an authentication authority exists and registers its two inner handlers on the client connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:142-149). The authority side is [jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java] (login URL creation, logout processing). Wire shape: docs/04-protocol-reference.md "`<login-url>` / logout IQs".

## Behavior notes

1. `login-url` get requires a `room` attribute; missing room answers `not-acceptable` (jicofo:.../AuthenticationIqHandler.kt:37, 95-96). Blank `machineUID` answers `bad-request` with a message (jicofo:.../AuthenticationIqHandler.kt:40-42, 97-98).
2. The result echoes the request stanza id and `from`, and carries the URL from `authAuthority.createLoginUrl(machineUID, peerFullJid, roomName, popup)`; `popup` comes from the boolean attribute (jicofo:.../AuthenticationIqHandler.kt:44-50, 38).
3. When `clientProxy` is configured, the `from` JID is re-parsed through `parseJidFromClientProxyJid` (mod_client_proxy substitution) and the response goes to the original `from` (jicofo:.../AuthenticationIqHandler.kt:62-67, 82-86). This is wire-visible behavior for proxied clients.
4. Logout is a set IQ passed straight to `authAuthority.processLogoutIq`, which builds the response (jicofo:.../AuthenticationIqHandler.kt:53).
5. Both handlers are sync-mode Smack handlers; a non-matching IQ type answers `internal-server-error` (jicofo:.../AuthenticationIqHandler.kt:55-72, 74-91, 99-100).
6. Error helper set: `not_acceptable`, `bad_request` with text, `internal_server_error` (jicofo:.../AuthenticationIqHandler.kt:93-100).

## Rust design

Two arms of the focus crate's IQ router: `enum IqRequest { LoginUrl(LoginUrlIq), Logout(LogoutIq) }`, each returning a response IQ or an error before any await. No shared state lives here; the authority owns sessions. Port the client-proxy JID substitution as a pure function applied before dispatch, keeping the response-addressing behavior of fact 3. Errors as typed enum mapped to stanza conditions (facts 1, 5-6). Serialization with `crates/protocol` types plus `quick-xml`.

## Performance opportunities

None applies. Two low-rate IQ types, no loops, no per-message allocations beyond the response.

## Tests and fixtures

No upstream test file exists for this handler. Required fixtures (`auth-iq/`): a `login-url` get with room/machineUID/popup and its result, the `bad-request` case, a client-proxy-substituted get, and a logout set with its authority response. Risk medium; fixtures are the review gate (docs/11 rule 3.1.4).

## Open questions

1. Exact client-proxy JID format handled by `parseJidFromClientProxyJid` (defined in jicofo-common Util). Resolve by reading the Util record or `reference/jicofo/jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt`. Unverified here. resolved: parseJidFromClientProxyJid is defined at jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt:37-60 (client-proxy domain + escaped localpart format)
